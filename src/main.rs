use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let app_root = std::env::var_os("APP_BASE_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    if app_root.join("resources/views/app.html").is_file() {
        std::env::set_current_dir(app_root).expect("could not switch to the application base path");
    }

    dotenvy::dotenv().ok();
    app::configure().run()
}
