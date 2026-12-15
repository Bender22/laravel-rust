mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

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
