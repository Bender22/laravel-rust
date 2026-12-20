use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{MoneyEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMoneyEntry {
    entry_type: String,
    category: String,
    description: Option<String>,
    #[validate(min_value(1), max_value(100000000000))]
    amount_cents: i64,
    entry_date: laravel::time::civil::Date,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMoneyEntry {
    entry_type: String,
    category: String,
    description: Option<String>,
    #[validate(min_value(1), max_value(100000000000))]
    amount_cents: i64,
    entry_date: laravel::time::civil::Date,
}

fn validate_entry(entry_type: &str, category: &str) -> laravel::Result<()> {
    if !matches!(entry_type, "income" | "expense") {
        invalid!(entry_type => "Selecciona un tipo de movimiento válido.");
    }
    if !matches!(
        category,
        "Salario"
            | "Vivienda"
            | "Alimentación"
            | "Transporte"
            | "Salud"
            | "Ocio"
            | "Facturas"
            | "Compras"
            | "Préstamo"
            | "Ahorro"
            | "Otros"
    ) {
        invalid!(category => "Selecciona una categoría válida.");
    }
    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let entries = MoneyEntry::query()
        .filter(MoneyEntry::user_id.eq(user.id))
        .order_by(MoneyEntry::entry_date.desc())
        .get()
        .await?;
    let today = laravel::now().format("%Y-%m-%d").to_string();
    Ok(inertia::render("Money/Index", props! { user, entries, today }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreMoneyEntry>,
) -> laravel::Result<Redirect> {
    validate_entry(&form.entry_type, &form.category)?;
    create!(MoneyEntry {
        user_id: user.id,
        entry_type: form.entry_type,
        category: form.category,
        description: form.description,
        amount_cents: form.amount_cents,
        entry_date: form.entry_date,
    })
    .await?;
    Ok(Redirect::to("/money"))
}

pub async fn update_entry(
    Authenticated(user): Authenticated<User>,
    mut money_entry: MoneyEntry,
    Valid(form): Valid<UpdateMoneyEntry>,
) -> laravel::Result<Redirect> {
    if money_entry.user_id != user.id {
        return Err(laravel::abort(403));
    }
    validate_entry(&form.entry_type, &form.category)?;
    update!(money_entry {
        entry_type: form.entry_type,
        category: form.category,
        description: form.description,
        amount_cents: form.amount_cents,
        entry_date: form.entry_date,
    })
    .await?;
    Ok(Redirect::to("/money"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, money_entry: MoneyEntry) -> laravel::Result<Redirect> {
    if money_entry.user_id != user.id {
        return Err(laravel::abort(403));
    }
    money_entry.delete().await?;
    Ok(Redirect::to("/money"))
}
