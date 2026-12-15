use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use crate::models::{LotoCombination, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreLotoNumbers {
    #[validate(required, min_items(6), max_items(6), distinct, each(min_value(1), max_value(49)))]
    numbers: Vec<i32>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let combinations = LotoCombination::query()
        .filter(LotoCombination::deleted_at.is_null())
        .order_by(LotoCombination::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("Loto/Index", props! { user, combinations }))
}

pub async fn store(Valid(input): Valid<StoreLotoNumbers>) -> laravel::Result<Redirect> {
    let numbers = input.numbers;

    let mut normalized = numbers.clone();
    normalized.sort_unstable();

    let combinations = LotoCombination::query()
        .filter(LotoCombination::deleted_at.is_null())
        .get()
        .await?;

    for combination in combinations {
        let mut existing = [
            combination.number_1,
            combination.number_2,
            combination.number_3,
            combination.number_4,
            combination.number_5,
            combination.number_6,
        ];
        existing.sort_unstable();

        if normalized == existing {
            invalid!(numbers => "Esa combinación existe.");
        }
    }

    create!(LotoCombination {
        number_1: numbers[0],
        number_2: numbers[1],
        number_3: numbers[2],
        number_4: numbers[3],
        number_5: numbers[4],
        number_6: numbers[5],
        deleted_at: None,
    })
    .await?;

    Ok(Redirect::to("/loto"))
}

pub async fn destroy(mut combination: LotoCombination) -> laravel::Result<Redirect> {
    update!(combination { deleted_at: Some(laravel::now()) }).await?;
    Ok(Redirect::to("/loto"))
}
