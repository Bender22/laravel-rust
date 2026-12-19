#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use base64::Engine;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const APP_NAME: &str = "Salarios";
const PREFERRED_PORT: u16 = 8765;

fn main() {
    if let Err(message) = run() {
        record_startup_error(&message);
        show_error(&message);
    }
}

fn record_startup_error(message: &str) {
    let Some(local_app_data) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return;
    };
    let directory = local_app_data.join("SalariosDesktop");
    if fs::create_dir_all(&directory).is_ok() {
        let _ = fs::write(directory.join("launcher-error.log"), message);
    }
}

fn run() -> Result<(), String> {
    let package_dir = std::env::current_exe()
        .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))?
        .parent()
        .ok_or_else(|| "No se encontró la carpeta de la aplicación.".to_owned())?
        .to_path_buf();
    let app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "Windows no proporcionó la carpeta LOCALAPPDATA.".to_owned())?
        .join("SalariosDesktop");
    let runtime = app_data.join("runtime");
    let storage_app = runtime.join("storage").join("app");
    let package_id = fs::read_to_string(package_dir.join("desktop-build-id.txt"))
        .map_err(|error| format!("No se pudo leer la versión del paquete: {error}"))?;

    for folder in ["public", "resources", "database"] {
        let source = package_dir.join(folder);
        if !source.is_dir() {
            return Err(format!("Falta la carpeta '{folder}' junto a SalariosDesktop.exe."));
        }
    }

    let server_exe = package_dir.join("laravel-rust.exe");
    if !server_exe.is_file() {
        return Err("Falta laravel-rust.exe junto a SalariosDesktop.exe.".to_owned());
    }
    fs::create_dir_all(&storage_app).map_err(|error| format!("No se pudo crear la carpeta de datos: {error}"))?;
    let installed_build_path = storage_app.join("desktop-build-id");
    let installed_build = fs::read_to_string(&installed_build_path).unwrap_or_default();
    if installed_build != package_id {
        for folder in ["public", "resources", "database"] {
            copy_directory(&package_dir.join(folder), &runtime.join(folder))
                .map_err(|error| format!("No se pudo preparar '{folder}': {error}"))?;
        }
        fs::write(&installed_build_path, &package_id)
            .map_err(|error| format!("No se pudo guardar la versión instalada: {error}"))?;
    }
    let env_example = package_dir.join(".env.example");
    if env_example.exists() && !runtime.join(".env").exists() {
        fs::copy(env_example, runtime.join(".env"))
            .map_err(|error| format!("No se pudo preparar la configuración: {error}"))?;
    }

    let app_key_path = storage_app.join("desktop-key");
    if !app_key_path.exists() {
        let key = rand::random::<[u8; 32]>();
        let key = format!("base64:{}", base64::engine::general_purpose::STANDARD.encode(key));
        fs::write(&app_key_path, key).map_err(|error| format!("No se pudo guardar la clave local: {error}"))?;
    }
    let app_key =
        fs::read_to_string(&app_key_path).map_err(|error| format!("No se pudo leer la clave local: {error}"))?;

    let port = load_or_choose_port(&app_data.join("desktop-port"))?;
    ensure_port_available(port)?;
    let url = format!("http://127.0.0.1:{port}");
    let server_log = File::create(storage_app.join("desktop-server.log"))
        .map_err(|error| format!("No se pudo crear el registro de inicio: {error}"))?;
    let server_error = server_log
        .try_clone()
        .map_err(|error| format!("No se pudo abrir el registro de errores: {error}"))?;
    let migration_id = fs::read_to_string(package_dir.join("desktop-migrations-id.txt"))
        .map_err(|error| format!("No se pudo leer la versión de las migraciones: {error}"))?;
    let installed_migrations_path = storage_app.join("desktop-migrations-id");
    let installed_migrations = fs::read_to_string(&installed_migrations_path).unwrap_or_default();
    if installed_migrations != migration_id {
        let migration_log = File::create(storage_app.join("desktop-migration.log"))
            .map_err(|error| format!("No se pudo crear el registro de migración: {error}"))?;
        let migration_error = migration_log
            .try_clone()
            .map_err(|error| format!("No se pudo abrir el registro de migración: {error}"))?;

        let mut migration = Command::new(&server_exe);
        migration
            .arg("migrate")
            .arg("--force")
            .current_dir(&runtime)
            .stdout(Stdio::from(migration_log))
            .stderr(Stdio::from(migration_error));
        set_app_environment(&mut migration, &runtime, &app_key, port, &url);
        hide_console(&mut migration);
        let status = migration
            .status()
            .map_err(|error| format!("No se pudo preparar la base de datos: {error}"))?;
        if !status.success() {
            return Err(format!(
                "No se pudieron aplicar las migraciones. Consulta {}.",
                storage_app.join("desktop-migration.log").display()
            ));
        }
        fs::write(&installed_migrations_path, migration_id)
            .map_err(|error| format!("No se pudo guardar la versión de las migraciones: {error}"))?;
    }

    let mut server = Command::new(&server_exe);
    server
        .current_dir(&runtime)
        .stdout(Stdio::from(server_log))
        .stderr(Stdio::from(server_error));
    set_app_environment(&mut server, &runtime, &app_key, port, &url);
    hide_console(&mut server);
    let mut server = server
        .spawn()
        .map_err(|error| format!("No se pudo iniciar el servidor local: {error}"))?;

    if let Err(error) = wait_for_server(&mut server, port) {
        let _ = server.kill();
        let _ = server.wait();
        return Err(format!(
            "El servidor local no respondió. Consulta {}. ({error})",
            storage_app.join("desktop-server.log").display()
        ));
    }

    let edge = find_edge().ok_or_else(|| {
        let _ = server.kill();
        "Microsoft Edge no está instalado; hace falta para mostrar la ventana de la aplicación.".to_owned()
    })?;
    let profile = app_data.join("browser-profile");
    if let Err(error) = configure_browser_profile(&profile) {
        let _ = server.kill();
        return Err(format!("No se pudo configurar la ventana de la aplicación: {error}"));
    }

    let heartbeat = storage_app.join("desktop-heartbeat");
    let close_signal = storage_app.join("desktop-close-signal");
    let _ = fs::remove_file(&heartbeat);
    let _ = fs::remove_file(&close_signal);
    let browser = Command::new(edge)
        .arg(format!("--app={url}"))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-sync")
        .arg("--disable-background-mode")
        .arg("--disable-gpu")
        .arg("--disable-extensions")
        .arg("--disable-features=PasswordManagerOnboarding")
        .spawn();

    let mut browser = match browser {
        Ok(browser) => browser,
        Err(error) => {
            let _ = server.kill();
            return Err(format!("No se pudo abrir la ventana de la aplicación: {error}"));
        }
    };

    let close_result = wait_for_app_close(&mut server, &heartbeat, &close_signal);
    if browser.try_wait().ok().flatten().is_none() {
        let _ = browser.kill();
        let _ = browser.wait();
    }
    let _ = server.kill();
    let _ = server.wait();
    close_result
}

fn set_app_environment(command: &mut Command, runtime: &Path, app_key: &str, port: u16, url: &str) {
    command
        .env("APP_BASE_PATH", runtime)
        .env("APP_NAME", APP_NAME)
        .env("APP_ENV", "production")
        .env("APP_DEBUG", "false")
        .env("DESKTOP_MODE", "true")
        .env("APP_KEY", app_key.trim())
        .env("APP_URL", url)
        .env("DB_CONNECTION", "sqlite")
        .env("DATABASE_URL", "sqlite://storage/app/database.sqlite?mode=rwc")
        .env("SQLITE_DATABASE_URL", "sqlite://storage/app/database.sqlite?mode=rwc")
        .env("SERVER_HOST", "127.0.0.1")
        .env("SERVER_PORT", port.to_string());
}

#[cfg(target_os = "windows")]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x08000000);
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_: &mut Command) {}

fn copy_directory(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&source_path, &destination_path)?;
        } else {
            fs::copy(source_path, destination_path)?;
        }
    }
    Ok(())
}

fn ensure_port_available(port: u16) -> Result<(), String> {
    let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    for _ in 0..40 {
        if TcpListener::bind(address).is_ok() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(250));
    }

    Err(format!(
        "El puerto local {port} sigue ocupado. Cierra otra instancia de Salarios y vuelve a intentarlo."
    ))
}

fn load_or_choose_port(path: &Path) -> Result<u16, String> {
    if let Ok(value) = fs::read_to_string(path)
        && let Ok(port) = value.trim().parse::<u16>()
        && port > 0
    {
        return Ok(port);
    }

    let preferred = TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), PREFERRED_PORT));
    let listener = match preferred {
        Ok(listener) => listener,
        Err(_) => TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
            .map_err(|error| format!("No se pudo elegir un puerto local: {error}"))?,
    };
    let port = listener
        .local_addr()
        .map_err(|error| format!("No se pudo obtener el puerto local: {error}"))?
        .port();
    drop(listener);
    fs::write(path, port.to_string()).map_err(|error| format!("No se pudo guardar el puerto local: {error}"))?;
    Ok(port)
}

fn wait_for_server(server: &mut Child, port: u16) -> Result<(), String> {
    let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    for _ in 0..120 {
        if let Some(status) = server
            .try_wait()
            .map_err(|error| format!("No se pudo comprobar el servidor: {error}"))?
        {
            return Err(format!("El servidor terminó con el código {status}."));
        }
        if let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_millis(250)) {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            let request = format!("GET /up HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
            let mut response = [0_u8; 32];
            if stream.write_all(request.as_bytes()).is_ok()
                && stream.read(&mut response).is_ok()
                && response.starts_with(b"HTTP/1.1 200")
            {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("se agotó el tiempo de espera".to_owned())
}

fn find_edge() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .map(|directory| directory.join(r"Microsoft\Edge\Application\msedge.exe"))
        .find(|path| path.is_file())
}

fn configure_browser_profile(profile: &Path) -> Result<(), String> {
    let default_profile = profile.join("Default");
    fs::create_dir_all(&default_profile).map_err(|error| format!("No se pudo crear el perfil de Edge: {error}"))?;
    let preferences_path = default_profile.join("Preferences");
    let mut preferences: Value = if preferences_path.exists() {
        let content = fs::read_to_string(&preferences_path)
            .map_err(|error| format!("No se pudo leer las preferencias: {error}"))?;
        serde_json::from_str(&content)
            .map_err(|error| format!("Las preferencias del perfil no son válidas: {error}"))?
    } else {
        json!({})
    };

    preferences["credentials_enable_service"] = json!(false);
    preferences["profile"]["password_manager_enabled"] = json!(false);
    preferences["profile"]["default_content_setting_values"]["notifications"] = json!(2);
    preferences["autofill"]["profile_enabled"] = json!(false);
    preferences["autofill"]["credit_card_enabled"] = json!(false);

    let serialized = serde_json::to_vec(&preferences)
        .map_err(|error| format!("No se pudieron guardar las preferencias: {error}"))?;
    fs::write(preferences_path, serialized).map_err(|error| format!("No se pudieron guardar las preferencias: {error}"))
}

fn wait_for_app_close(server: &mut Child, heartbeat: &Path, close_signal: &Path) -> Result<(), String> {
    let started = Instant::now();
    let mut received_heartbeat = false;
    let mut close_signal_seen = None;

    loop {
        if let Some(status) = server
            .try_wait()
            .map_err(|error| format!("No se pudo comprobar el servidor local: {error}"))?
        {
            return Err(format!("El servidor local se cerró con el código {status}."));
        }

        if let Ok(metadata) = fs::metadata(heartbeat)
            && let Ok(modified) = metadata.modified()
        {
            let age = modified.elapsed().unwrap_or_default();
            if age < Duration::from_secs(8) {
                received_heartbeat = true;
            } else if received_heartbeat {
                return Ok(());
            }
        } else if received_heartbeat {
            return Ok(());
        }

        if close_signal.exists() {
            let signal_seen = close_signal_seen.get_or_insert_with(Instant::now);
            if signal_seen.elapsed() >= Duration::from_secs(3) {
                return Ok(());
            }
        } else {
            close_signal_seen = None;
        }

        if !received_heartbeat && started.elapsed() > Duration::from_secs(45) {
            return Err("La ventana no llegó a conectarse con el servidor local.".to_owned());
        }

        thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(target_os = "windows")]
fn show_error(message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    let text: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    let caption: Vec<u16> = OsStr::new(APP_NAME).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_error(message: &str) {
    eprintln!("{message}");
}
