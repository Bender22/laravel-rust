use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[transform(lowercase)]
    #[validate(required, max_length(80), unique(User::username))]
    username: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255), unique(User::email))]
    email: Option<String>,
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required)]
    role: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdminPassword {
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserRole {
    #[validate(required)]
    role: String,
}

pub async fn index(Authenticated(admin): Authenticated<User>) -> laravel::Result<Page> {
    ensure_accounts_access(&admin).await?;
    let users = User::query().order_by(User::username.asc()).get().await?;
    let mut roles = Role::query().order_by(Role::name.asc()).get().await?;
    if !admin.is_administrator() {
        roles.retain(|role| !role.can_manage_settings);
    }
    Ok(inertia::render("Admin/Users", props! { users, roles, user => admin }))
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    Valid(form): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    ensure_accounts_access(&admin).await?;
    if Role::first_where(Role::slug.eq(form.role.clone())).await?.is_none() {
        invalid!(role => "Selecciona un rol válido.");
    }
    if form.role == "admin" && !admin.is_administrator() {
        invalid!(role => "Solo un administrador puede asignar el rol Administrador.");
    }
    if !admin.is_administrator()
        && Role::first_where(Role::slug.eq(form.role.clone()))
            .await?
            .is_some_and(|role| role.can_manage_settings)
    {
        invalid!(role => "Solo un administrador puede asignar permisos de Ajustes.");
    }
    let email = match form.email {
        Some(email) => email,
        None => placeholder_email(&form.username).await?,
    };
    create!(User {
        username: form.username,
        email,
        name: User::capitalize_initial(&form.name),
        email_verified_at: None,
        password: &form.password,
        role: form.role,
        is_admin: false,
        must_change_password: false,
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
    ensure_accounts_access(&admin).await?;
    if user.is_administrator() && !admin.is_administrator() {
        return Err(laravel::abort(403));
    }
    update!(user {
        password: &form.password,
        must_change_password: true,
        token_version: user.token_version + 1
    })
    .await?;
    Ok(Redirect::to("/admin/users"))
}

pub async fn update_role(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UpdateUserRole>,
) -> laravel::Result<Redirect> {
    ensure_accounts_access(&admin).await?;
    if user.is_administrator() && !admin.is_administrator() {
        return Err(laravel::abort(403));
    }
    if Role::first_where(Role::slug.eq(form.role.clone())).await?.is_none() {
        invalid!(role => "Selecciona un rol válido.");
    }

    if form.role == "admin" && !admin.is_administrator() {
        invalid!(role => "Solo un administrador puede asignar el rol Administrador.");
    }
    if !admin.is_administrator()
        && Role::first_where(Role::slug.eq(form.role.clone()))
            .await?
            .is_some_and(|role| role.can_manage_settings)
    {
        invalid!(role => "Solo un administrador puede asignar permisos de Ajustes.");
    }

    update!(user { role: form.role }).await?;
    Ok(Redirect::to("/admin/users"))
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    ensure_accounts_access(&admin).await?;
    if user.id == admin.id {
        invalid!(user => "No puedes eliminar la cuenta con la que has iniciado sesión.");
    }
    if user.is_administrator() {
        invalid!(user => "No se pueden eliminar cuentas de administrador.");
    }

    user.delete().await?;
    Ok(Redirect::to("/admin/users"))
}

async fn ensure_accounts_access(user: &User) -> laravel::Result<()> {
    if user.is_administrator() {
        return Ok(());
    }

    let can_manage_accounts = Role::first_where(Role::slug.eq(user.role.clone()))
        .await?
        .is_some_and(|role| role.can_manage_accounts);
    if can_manage_accounts {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

pub(super) async fn placeholder_email(username: &str) -> laravel::Result<String> {
    let encoded = username.bytes().map(|byte| format!("{byte:02x}")).collect::<String>();
    let mut suffix_number = 0;

    loop {
        let suffix = if suffix_number == 0 {
            String::new()
        } else {
            format!("-{suffix_number}")
        };
        let email = format!("no-email+{encoded}{suffix}@users.focus.invalid");
        if User::first_where(User::email.eq(email.clone())).await?.is_none() {
            return Ok(email);
        }
        suffix_number += 1;
    }
}
