#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() {
    if let Err(message) = launch() {
        show_error(&message);
    }
}

fn launch() -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("No se pudo localizar el ejecutable: {error}"))?;
    let folder = executable
        .parent()
        .ok_or_else(|| "No se encontró la carpeta de la aplicación.".to_owned())?;
    let script = folder.join("Start-Salarios.ps1");

    if !script.is_file() {
        return Err("Falta Start-Salarios.ps1 junto al ejecutable.".to_owned());
    }

    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "Windows no proporcionó la carpeta LOCALAPPDATA.".to_owned())?;
    let log_folder = local_app_data.join("SalariosDesktop");
    std::fs::create_dir_all(&log_folder)
        .map_err(|error| format!("No se pudo crear la carpeta de datos: {error}"))?;
    let log = File::create(log_folder.join("launcher.log"))
        .map_err(|error| format!("No se pudo crear el registro de inicio: {error}"))?;
    let error_log = log
        .try_clone()
        .map_err(|error| format!("No se pudo abrir el registro de errores: {error}"))?;

    let mut command = Command::new("powershell.exe");
    command
        .arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(script)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(error_log));

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }

    let status = command
        .status()
        .map_err(|error| format!("No se pudo iniciar PowerShell: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "No se pudo iniciar Salarios. Consulta el registro en {}.",
            log_folder.join("launcher.log").display()
        ))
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
    let caption: Vec<u16> = OsStr::new("Salarios").encode_wide().chain(Some(0)).collect();

    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_error(message: &str) {
    eprintln!("{message}");
}
