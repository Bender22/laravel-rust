use crate::models::{LotoCombination, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreLotoNumbers {
    #[validate(required, min_items(6), max_items(6), distinct, each(min_value(1), max_value(49)))]
    numbers: Vec<i32>,
}

#[laravel::query]
pub struct LotoFilters {
    #[validate(max_length(17))]
    search: Option<String>,
    #[validate(one_of(["5", "10"]))]
    page_size: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LotoFilters>,
) -> laravel::Result<Page> {
    let combinations_per_page = if filters.page_size.as_deref() == Some("10") {
        10
    } else {
        5
    };
    let combinations = LotoCombination::query()
        .filter(LotoCombination::user_id.eq(Some(user.id)))
        .filter(LotoCombination::deleted_at.is_null())
        .order_by(LotoCombination::created_at.desc())
        .order_by(LotoCombination::id.desc())
        .paginate(combinations_per_page)
        .page_name("combinations_page")
        .await?;
    let combinations = combinations.with_query_string();

    let search_numbers = filters.search.as_deref().map(parse_search_numbers).unwrap_or_default();

    let matching_combinations = if search_numbers.is_empty() {
        None
    } else {
        Some(
            LotoCombination::query()
                .filter(LotoCombination::user_id.eq(Some(user.id)))
                .filter(LotoCombination::deleted_at.is_null())
                .filter(db::any(vec![
                    LotoCombination::number_1.is_in(&search_numbers),
                    LotoCombination::number_2.is_in(&search_numbers),
                    LotoCombination::number_3.is_in(&search_numbers),
                    LotoCombination::number_4.is_in(&search_numbers),
                    LotoCombination::number_5.is_in(&search_numbers),
                    LotoCombination::number_6.is_in(&search_numbers),
                ]))
                .order_by(LotoCombination::created_at.desc())
                .order_by(LotoCombination::id.desc())
                .paginate(25)
                .page_name("matches_page")
                .await?
                .with_query_string(),
        )
    };

    Ok(inertia::render(
        "Loto/Index",
        props! { user, combinations, matching_combinations, search_numbers, combinations_per_page },
    ))
}

fn parse_search_numbers(search: &str) -> Vec<i32> {
    let mut numbers = Vec::new();

    for number in search.split(',').filter_map(|value| value.parse::<i32>().ok()) {
        if (1..=49).contains(&number) && !numbers.contains(&number) {
            numbers.push(number);
        }
    }

    numbers
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreLotoNumbers>,
) -> laravel::Result<Redirect> {
    let numbers = input.numbers;

    let mut normalized = numbers.clone();
    normalized.sort_unstable();

    let combinations = LotoCombination::query()
        .filter(LotoCombination::user_id.eq(Some(user.id)))
        .filter(LotoCombination::deleted_at.is_null())
        .filter(db::all(vec![
            LotoCombination::number_1.is_in(&numbers),
            LotoCombination::number_2.is_in(&numbers),
            LotoCombination::number_3.is_in(&numbers),
            LotoCombination::number_4.is_in(&numbers),
            LotoCombination::number_5.is_in(&numbers),
            LotoCombination::number_6.is_in(&numbers),
        ]))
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
        user_id: Some(user.id),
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

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut combination: LotoCombination,
) -> laravel::Result<Redirect> {
    if combination.user_id != Some(user.id) {
        return Err(laravel::abort(404));
    }

    update!(combination {
        deleted_at: Some(laravel::now())
    })
    .await?;
    Ok(Redirect::to("/loto"))
}
