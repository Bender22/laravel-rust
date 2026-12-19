use laravel::db::seeder;
use laravel::model::create;

use crate::models::{LotoCombination, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    if User::first_where(User::email.eq("test@example.com")).await?.is_none() {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    if User::first_where(User::username.eq("admin")).await?.is_none() {
        create!(User {
            username: "admin",
            name: "Administrator",
            email: "admin@example.com",
            email_verified_at: laravel::now(),
            password: "admin",
            is_admin: true,
            must_change_password: true,
            token_version: 0,
        })
        .await?;
    }

    if LotoCombination::first_where(LotoCombination::deleted_at.is_null())
        .await?
        .is_none()
    {
        create!(LotoCombination {
            number_1: 5,
            number_2: 13,
            number_3: 22,
            number_4: 28,
            number_5: 36,
            number_6: 47,
            deleted_at: None,
        })
        .await?;
    }

    Ok(())
}
