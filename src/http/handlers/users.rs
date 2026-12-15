use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(80), unique(User::username))]
    username: String,
    #[validate(required, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdminPassword {
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn index(Authenticated(admin): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&admin)?;
    let users = User::query().order_by(User::username.asc()).get().await?;
    Ok(inertia::render("Admin/Users", props! { users, user => admin }))
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    Valid(form): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    ensure_admin(&admin)?;
    create!(User {
        username: form.username,
        email: form.email,
        name: form.name,
        email_verified_at: None,
        password: &form.password,
        is_admin: false,
        must_change_password: true,
        token_version: 0,
    })
    .await?;
    Ok(Redirect::to("/admin/users"))
}

pub async fn update_password(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<AdminPassword>,
) -> laravel::Result<Redirect> {
    ensure_admin(&admin)?;
    update!(user {
        password: &form.password,
        must_change_password: true,
        token_version: user.token_version + 1
    })
    .await?;
    Ok(Redirect::to("/admin/users"))
}

fn ensure_admin(user: &User) -> laravel::Result<()> {
    if !user.is_admin {
        return Err(laravel::abort(403));
    }

    Ok(())
}
