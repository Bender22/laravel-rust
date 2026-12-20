use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Role, User};

#[derive(Serialize)]
struct PagePermissions {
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

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let permissions = match user {
            Some(user) if user.is_administrator() => PagePermissions {
                can_home: true,
                can_tasks: true,
                can_loto: true,
                can_add_loto: true,
                can_delete_loto: true,
                can_salary: true,
                can_money: true,
                can_manage_accounts: true,
                can_manage_settings: true,
            },
            Some(user) => Role::first_where(Role::slug.eq(user.role)).await?.map_or_else(
                || PagePermissions {
                    can_home: false,
                    can_tasks: false,
                    can_loto: false,
                    can_add_loto: false,
                    can_delete_loto: false,
                    can_salary: false,
                    can_money: false,
                    can_manage_accounts: false,
                    can_manage_settings: false,
                },
                |role| PagePermissions {
                    can_home: role.can_home,
                    can_tasks: role.can_tasks,
                    can_loto: role.can_loto,
                    can_add_loto: role.can_add_loto,
                    can_delete_loto: role.can_delete_loto,
                    can_salary: role.can_salary,
                    can_money: role.can_money,
                    can_manage_accounts: role.can_manage_accounts,
                    can_manage_settings: role.can_manage_settings,
                },
            ),
            None => PagePermissions {
                can_home: false,
                can_tasks: false,
                can_loto: false,
                can_add_loto: false,
                can_delete_loto: false,
                can_salary: false,
                can_money: false,
                can_manage_accounts: false,
                can_manage_settings: false,
            },
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            permissions,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
