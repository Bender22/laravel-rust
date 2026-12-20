mod handle_inertia_requests;
mod require_role_access;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use require_role_access::{
    require_home_access, require_loto_access, require_loto_add, require_loto_delete, require_money_access,
    require_salary_access, require_tasks_access,
};

use crate::models::User;

#[middleware]
pub async fn require_password_change(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    if user.is_some_and(|user| user.must_change_password) {
        return Ok(Redirect::to("/settings/password").into_response());
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
