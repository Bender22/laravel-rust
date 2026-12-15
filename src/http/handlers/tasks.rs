use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Task;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct StoreTask {
    #[validate(required, max_length(160))]
    title: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateTask {
    #[validate(required, max_length(160))]
    title: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    completed: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(Some(user.id)))
        .order_by(Task::created_at.desc())
        .get()
        .await?;
    Ok(inertia::render("Tasks/Index", props! { tasks, user }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTask>,
) -> laravel::Result<Redirect> {
    create!(Task {
        user_id: Some(user.id),
        title: input.title,
        description: input.description,
        completed: false
    })
    .await?;
    Ok(Redirect::to("/tasks"))
}

pub async fn update_task(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<UpdateTask>,
) -> laravel::Result<Redirect> {
    let mut task = task;
    ensure_owner(&task, &user)?;
    update!(task {
        title: input.title,
        description: input.description,
        completed: input.completed
    })
    .await?;
    Ok(Redirect::to("/tasks"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    ensure_owner(&task, &user)?;
    task.delete().await?;
    Ok(Redirect::to("/tasks"))
}

fn ensure_owner(task: &Task, user: &User) -> laravel::Result<()> {
    if task.user_id != Some(user.id) {
        return Err(laravel::abort(404));
    }

    Ok(())
}
