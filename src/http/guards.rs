use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::config::oauth::OAuth;
use crate::http::handlers::oauth::AccessTokenClaims;
use crate::models::User;

#[singleton]
pub struct JwtGuard;

impl RequestGuard for JwtGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };
        let config = laravel::config();
        let oauth = config.section::<OAuth>();
        let Some(secret) = oauth.jwt_secret.as_deref() else {
            return Ok(None);
        };

        let issuer = &oauth.issuer;
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[issuer]);
        validation.set_audience(&["focus-api"]);
        validation.leeway = 0;

        let Ok(key) = DecodingKey::from_secret(secret.as_bytes()) else {
            return Ok(None);
        };
        let Ok(token) = decode::<AccessTokenClaims>(token, &key, &validation) else {
            return Ok(None);
        };

        let Ok(user_id) = token.claims.sub.parse::<u64>() else {
            return Ok(None);
        };
        let Some(user) = User::first_where(User::id.eq(user_id)).await? else {
            return Ok(None);
        };

        Ok((user.token_version == token.claims.token_version).then_some(user))
    }
}
