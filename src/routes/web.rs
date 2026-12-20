use laravel::prelude::*;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};

use crate::http::handlers::{auth, home, loto, money, oauth, roles, salary_planner, settings, tasks, users};
use crate::http::middleware::{
    require_home_access, require_loto_access, require_loto_add, require_loto_delete, require_money_access,
    require_password_change, require_salary_access, require_tasks_access,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/settings", settings::index);
        route.get("/settings/password", auth::show_password);
        route.put("/settings/password", auth::update_password);
        route.put("/settings/database", settings::update_database_driver);
        route.middleware(require_password_change).group(|route| {
            route.middleware(require_home_access).group(|route| {
                route.get("/", home::index);
            });
            route.middleware(require_loto_access).group(|route| {
                route.get("/loto", loto::index);
            });
            route.middleware(require_loto_add).group(|route| {
                route.post("/loto/combinations", loto::store);
            });
            route.middleware(require_loto_delete).group(|route| {
                route.delete("/loto/combinations/{loto_combination}", loto::destroy);
            });
            route.middleware(require_salary_access).group(|route| {
                route.get("/salary-planner", salary_planner::index);
                route.put("/salary-planner/settings", salary_planner::update_settings);
                route.post("/salary-planner/work-days", salary_planner::store);
                route.put("/salary-planner/work-days/{work_day}", salary_planner::update_day);
                route.delete("/salary-planner/work-days/{work_day}", salary_planner::destroy);
            });
            route.middleware(require_money_access).group(|route| {
                route.get("/money", money::index);
                route.post("/money/entries", money::store);
                route.put("/money/entries/{money_entry}", money::update_entry);
                route.delete("/money/entries/{money_entry}", money::destroy);
            });
            route.middleware(require_tasks_access).group(|route| {
                route.get("/tasks", tasks::index);
                route.post("/tasks", tasks::store);
                route.put("/tasks/{task}", tasks::update_task);
                route.delete("/tasks/{task}", tasks::destroy);
                route.get("/oauth/authorize", oauth::show_authorization);
            });
            route.group(|route| {
                route.get("/admin/users", users::index);
                route.post("/admin/users", users::store);
                route.delete("/admin/users/{user}", users::destroy);
                route.put("/admin/users/{user}/password", users::update_password);
                route.put("/admin/users/{user}/role", users::update_role);
                route.post("/admin/roles", roles::store);
                route.put("/admin/roles/{role}", roles::update);
                route.delete("/admin/roles/{role}", roles::destroy);
            });
        });
    });

    route.fallback(async || laravel::abort(404));
}
