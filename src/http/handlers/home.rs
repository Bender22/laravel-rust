use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use crate::models::{Task, User};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(Some(user.id)))
        .order_by(Task::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("Home", props! { tasks, user }))
}
