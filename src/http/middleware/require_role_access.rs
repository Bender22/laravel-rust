use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{Role, User};

#[derive(Default)]
struct Access {
    can_home: bool,
    can_tasks: bool,
    can_loto: bool,
    can_add_loto: bool,
    can_delete_loto: bool,
    can_salary: bool,
    can_money: bool,
    can_manage_accounts: bool,
    can_manage_settings: bool,
}

async fn access(request: &Request) -> laravel::Result<Access> {
    let Some(user): Option<User> = request.user().await? else {
        return Ok(Access::default());
    };

    if user.is_administrator() {
        return Ok(Access {
            can_home: true,
            can_tasks: true,
            can_loto: true,
            can_add_loto: true,
            can_delete_loto: true,
            can_salary: true,
            can_money: true,
            can_manage_accounts: true,
            can_manage_settings: true,
        });
    }

    Ok(Role::first_where(Role::slug.eq(user.role))
        .await?
        .map_or_else(Access::default, |role| Access {
            can_home: role.can_home,
            can_tasks: role.can_tasks,
            can_loto: role.can_loto,
            can_add_loto: role.can_add_loto,
            can_delete_loto: role.can_delete_loto,
            can_salary: role.can_salary,
            can_money: role.can_money,
            can_manage_accounts: role.can_manage_accounts,
            can_manage_settings: role.can_manage_settings,
        }))
}

#[middleware]
pub async fn require_home_access(request: Request, next: Next) -> laravel::Result<Response> {
    let access = access(&request).await?;
    if access.can_home {
        return Ok(next.run(request).await);
    }
    if access.can_tasks {
        return Ok(Redirect::to("/tasks").into_response());
    }
    if access.can_loto {
        return Ok(Redirect::to("/loto").into_response());
    }
    if access.can_salary {
        return Ok(Redirect::to("/salary-planner").into_response());
    }
    if access.can_money {
        return Ok(Redirect::to("/money").into_response());
    }
    if access.can_manage_accounts {
        return Ok(Redirect::to("/admin/users").into_response());
    }
    if access.can_manage_settings {
        return Ok(Redirect::to("/settings").into_response());
    }

    Err(laravel::abort(403))
}

#[middleware]
pub async fn require_tasks_access(request: Request, next: Next) -> laravel::Result<Response> {
    if access(&request).await?.can_tasks {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}

#[middleware]
pub async fn require_loto_access(request: Request, next: Next) -> laravel::Result<Response> {
    if access(&request).await?.can_loto {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}

#[middleware]
pub async fn require_loto_add(request: Request, next: Next) -> laravel::Result<Response> {
    let access = access(&request).await?;
    if access.can_loto && access.can_add_loto {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}

#[middleware]
pub async fn require_loto_delete(request: Request, next: Next) -> laravel::Result<Response> {
    let access = access(&request).await?;
    if access.can_loto && access.can_delete_loto {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}

#[middleware]
pub async fn require_salary_access(request: Request, next: Next) -> laravel::Result<Response> {
    if access(&request).await?.can_salary {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}

#[middleware]
pub async fn require_money_access(request: Request, next: Next) -> laravel::Result<Response> {
    if access(&request).await?.can_money {
        Ok(next.run(request).await)
    } else {
        Err(laravel::abort(403))
    }
}
