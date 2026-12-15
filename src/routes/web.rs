use laravel::prelude::*;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};

use crate::http::handlers::{auth, home, loto, oauth, tasks, users};
use crate::http::middleware::require_password_change;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/settings/password", auth::show_password);
        route.put("/settings/password", auth::update_password);
        route.middleware(require_password_change).group(|route| {
            route.get("/", home::index);
            route.get("/tasks", tasks::index);
            route.get("/loto", loto::index);
            route.post("/loto/combinations", loto::store);
            route.delete("/loto/combinations/{loto_combination}", loto::destroy);
            route.get("/oauth/authorize", oauth::show_authorization);
            route.post("/tasks", tasks::store);
            route.put("/tasks/{task}", tasks::update_task);
            route.delete("/tasks/{task}", tasks::destroy);
            route.get("/admin/users", users::index);
            route.post("/admin/users", users::store);
            route.put("/admin/users/{user}/password", users::update_password);
        });
    });

    route.fallback(async || laravel::abort(404));
}
