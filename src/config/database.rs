use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    let active_url = env.get::<String>("DATABASE_URL").unwrap_or_default();
    let postgres_url = env.get::<String>("POSTGRES_DATABASE_URL").unwrap_or_else(|| {
        if active_url.starts_with("postgres://") || active_url.starts_with("postgresql://") {
            active_url.clone()
        } else {
            "postgres://postgres@127.0.0.1/laravel".into()
        }
    });
    let sqlite_url = env.get::<String>("SQLITE_DATABASE_URL").unwrap_or_else(|| {
        if active_url.starts_with("sqlite:") {
            active_url.clone()
        } else {
            "sqlite://storage/app/database.sqlite?mode=rwc".into()
        }
    });

    let testing = env.get::<String>("APP_ENV").unwrap_or_default() == "testing";
    let persisted_driver = (!testing)
        .then(|| std::fs::read_to_string("storage/app/database-driver").ok())
        .flatten()
        .map(|driver| driver.trim().to_owned())
        .filter(|driver| matches!(driver.as_str(), "postgres" | "sqlite"));
    if let Some(driver) = persisted_driver {
        database.default = driver;
    }

    database
        .add_connection("postgres", ConnectionConfig::new(postgres_url))
        .add_connection("sqlite", ConnectionConfig::new(sqlite_url));

    if testing || !std::path::Path::new("storage/app/database-driver").exists() {
        database.apply_env(env);
    }

    database
}
