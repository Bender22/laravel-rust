use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required)]
    username: String,
    #[validate(required)]
    password: Password,
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[transform(lowercase)]
    #[validate(required, max_length(80), unique(User::username))]
    username: String,
    #[validate(required, max_length(120))]
    name: String,
    #[validate(email, max_length(255), unique(User::email))]
    email: Option<String>,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn register(auth: Auth<User>, form: Valid<Register>) -> laravel::Result<Redirect> {
    let email = match form.email.clone() {
        Some(email) => email,
        None => super::users::placeholder_email(&form.username).await?,
    };
    let user = laravel::model::create!(User {
        username: form.username.clone(),
        name: User::capitalize_initial(&form.name),
        email,
        email_verified_at: None,
        password: &form.password,
        role: "user",
        is_admin: false,
        must_change_password: false,
        token_version: 0,
    })
    .await?;

    auth.login(&user).remember(true).await?;
    Ok(Redirect::to("/"))
}

pub async fn login(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.username.to_lowercase(), form.request().ip());
    rate_limit::check(&key, limit).await??;

    let user = match auth
        .attempt(&form.username, &form.password)
        .remember(form.remember)
        .await
    {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;
    Ok(if user.must_change_password {
        Redirect::to("/settings/password")
    } else {
        Redirect::to("/")
    })
}

pub async fn logout(auth: Auth<User>, inertia: inertia::Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}

pub async fn show_password(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "Auth/Password",
        props! { mustChange => user.must_change_password, user },
    )
}

pub async fn update_password(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    update!(user {
        must_change_password: false,
        token_version: user.token_version + 1
    })
    .await?;
    Ok(Redirect::to("/"))
}
