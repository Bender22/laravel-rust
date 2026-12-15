use laravel::auth::{Authenticate, Authenticated};
use laravel::prelude::*;
use serde_json::json;

use crate::http::{guards::JwtGuard, handlers::oauth};
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/oauth/token", oauth::exchange_code);
    route.middleware(Authenticate::via::<JwtGuard>()).group(|route| {
        route.get("/me", me);
    });
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}
