use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRole {
    #[validate(required, max_length(50))]
    name: String,
    can_home: bool,
    can_tasks: bool,
    can_loto: bool,
    can_add_loto: bool,
    can_delete_loto: bool,
    can_salary: bool,
    can_money: bool,
    can_manage_accounts: bool,
    can_manage_settings: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    #[validate(required, max_length(50))]
    name: String,
    can_home: bool,
    can_tasks: bool,
    can_loto: bool,
    can_add_loto: bool,
    can_delete_loto: bool,
    can_salary: bool,
    can_money: bool,
    can_manage_accounts: bool,
    can_manage_settings: bool,
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    Valid(form): Valid<StoreRole>,
) -> laravel::Result<Redirect> {
    ensure_admin(&admin)?;
    ensure_at_least_one_permission(
        form.can_home,
        form.can_tasks,
        form.can_loto,
        form.can_salary,
        form.can_money,
        form.can_manage_accounts,
        form.can_manage_settings,
    )?;

    let name = form.name.trim().to_owned();
    let slug = slugify(&name);
    if slug.is_empty() {
        invalid!(name => "Escribe un nombre válido para el rol.");
    }
    if Role::first_where(Role::name.eq(name.clone())).await?.is_some()
        || Role::first_where(Role::slug.eq(slug.clone())).await?.is_some()
    {
        invalid!(name => "Ya existe un rol con ese nombre.");
    }

    create!(Role {
        name,
        slug,
        can_home: form.can_home,
        can_tasks: form.can_tasks,
        can_loto: form.can_loto,
        can_add_loto: form.can_add_loto && form.can_loto,
        can_delete_loto: form.can_delete_loto && form.can_loto,
        can_salary: form.can_salary,
        can_money: form.can_money,
        can_manage_accounts: form.can_manage_accounts,
        can_manage_settings: form.can_manage_settings,
    })
    .await?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut role: Role,
    Valid(form): Valid<UpdateRole>,
) -> laravel::Result<Redirect> {
    ensure_admin(&admin)?;
    if role.slug == "admin" {
        return Err(laravel::abort(403));
    }
    ensure_at_least_one_permission(
        form.can_home,
        form.can_tasks,
        form.can_loto,
        form.can_salary,
        form.can_money,
        form.can_manage_accounts,
        form.can_manage_settings,
    )?;

    let name = form.name.trim().to_owned();
    if let Some(existing) = Role::first_where(Role::name.eq(name.clone())).await?
        && existing.id != role.id
    {
        invalid!(name => "Ya existe un rol con ese nombre.");
    }

    update!(role {
        name,
        can_home: form.can_home,
        can_tasks: form.can_tasks,
        can_loto: form.can_loto,
        can_add_loto: form.can_add_loto && form.can_loto,
        can_delete_loto: form.can_delete_loto && form.can_loto,
        can_salary: form.can_salary,
        can_money: form.can_money,
        can_manage_accounts: form.can_manage_accounts,
        can_manage_settings: form.can_manage_settings,
    })
    .await?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    ensure_admin(&admin)?;
    if matches!(role.slug.as_str(), "user" | "admin") {
        invalid!(role => "No se pueden eliminar los roles del sistema.");
    }
    if User::first_where(User::role.eq(role.slug.clone())).await?.is_some() {
        invalid!(role => "Primero asigna otro rol a las cuentas que lo usan.");
    }

    role.delete().await?;
    Ok(Redirect::to("/admin/users"))
}

fn ensure_admin(user: &User) -> laravel::Result<()> {
    if user.is_administrator() {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

fn ensure_at_least_one_permission(
    home: bool,
    tasks: bool,
    loto: bool,
    salary: bool,
    money: bool,
    accounts: bool,
    settings: bool,
) -> laravel::Result<()> {
    if !home && !tasks && !loto && !salary && !money && !accounts && !settings {
        invalid!(permissions => "Selecciona al menos una sección.");
    }

    Ok(())
}

fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;

    for character in name.to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('_');
            }
            slug.push(character);
            separator = false;
        } else {
            separator = true;
        }
    }

    slug
}
