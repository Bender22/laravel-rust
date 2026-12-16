use laravel::container::Inject;
use laravel::db::DatabaseManager;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDatabaseDriver {
    #[validate(required)]
    driver: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    database: Inject<DatabaseManager>,
) -> laravel::Result<Page> {
    ensure_settings_access(&user).await?;

    let active_database = database.default_connection_name();
    let pending_database = std::fs::read_to_string("storage/app/database-driver")
        .ok()
        .map(|driver| driver.trim().to_owned())
        .filter(|driver| matches!(driver.as_str(), "postgres" | "sqlite"))
        .unwrap_or_else(|| active_database.clone());

    Ok(inertia::render(
        "Settings/Index",
        props! { activeDatabase => active_database, pendingDatabase => pending_database, user },
    ))
}

pub async fn update_database_driver(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateDatabaseDriver>,
) -> laravel::Result<Redirect> {
    ensure_settings_access(&user).await?;
    if !matches!(form.driver.as_str(), "postgres" | "sqlite") {
        return Err(laravel::abort(422));
    }

    std::fs::create_dir_all("storage/app")?;
    std::fs::write("storage/app/database-driver", form.driver)?;
    Ok(Redirect::to("/settings"))
}

async fn ensure_settings_access(user: &User) -> laravel::Result<()> {
    if user.is_administrator() {
        return Ok(());
    }

    let can_manage_settings = Role::first_where(Role::slug.eq(user.role.clone()))
        .await?
        .is_some_and(|role| role.can_manage_settings);
    if can_manage_settings {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}
