use crate::models::User;
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render("Home", props! { user })
}
