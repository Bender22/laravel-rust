use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

use crate::config::oauth::OAuth;
use crate::models::{OAuthAuthorizationCode, OAuthRefreshToken, User};

const ACCESS_TOKEN_LIFETIME: Duration = Duration::from_secs(900);
const REFRESH_TOKEN_LIFETIME: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: String,
    pub scope: String,
    pub token_version: i32,
}

#[laravel::query]
pub struct AuthorizationRequest {
    response_type: String,
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    code_challenge_method: String,
    state: String,
    #[default]
    scope: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct TokenRequest {
    #[validate(required)]
    grant_type: String,
    #[validate(required)]
    client_id: String,
    redirect_uri: Option<String>,
    code: Option<String>,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Serialize)]
pub struct TokenResponse {
    access_token: String,
    token_type: &'static str,
    expires_in: u64,
    refresh_token: String,
    refresh_expires_in: u64,
    scope: String,
}

pub async fn show_authorization(
    Authenticated(user): Authenticated<User>,
    Query(request): Query<AuthorizationRequest>,
) -> laravel::Result<Redirect> {
    let config = laravel::config();
    let oauth = config.section::<OAuth>();

    if request.response_type != "code"
        || request.client_id != oauth.client_id
        || request.redirect_uri != oauth.redirect_uri
        || request.code_challenge_method != "S256"
        || request.state.is_empty()
        || !(43..=128).contains(&request.code_challenge.len())
        || !request
            .code_challenge
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err(laravel::abort(400));
    }

    let scope = if request.scope.is_empty() {
        "tasks:read".to_owned()
    } else {
        request.scope
    };

    if scope
        .split_ascii_whitespace()
        .any(|scope| !matches!(scope, "tasks:read" | "tasks:write"))
    {
        return Err(laravel::abort(400));
    }

    let code = create!(OAuthAuthorizationCode {
        code_hash: String::new(),
        user_id: user.id,
        client_id: request.client_id,
        redirect_uri: request.redirect_uri.clone(),
        code_challenge: request.code_challenge,
        scope,
        expires_at: laravel::now() + 5.minutes(),
    })
    .await?;

    let mut code = code;
    code.code_hash = hash_code(&code.id.to_string());
    laravel::model::update!(code {
        code_hash: code.code_hash.clone()
    })
    .await?;

    let mut redirect = Url::parse(&request.redirect_uri).map_err(|_| laravel::abort(400))?;
    redirect
        .query_pairs_mut()
        .append_pair("code", &code.id.to_string())
        .append_pair("state", &request.state);

    Ok(Redirect::to(redirect.as_str()))
}

pub async fn exchange_code(Valid(request): Valid<TokenRequest>) -> laravel::Result<Json<TokenResponse>> {
    let config = laravel::config();
    let oauth = config.section::<OAuth>();
    if request.client_id != oauth.client_id {
        return Err(laravel::abort(400));
    }

    let response = match request.grant_type.as_str() {
        "authorization_code" => exchange_authorization_code(&request, &oauth).await?,
        "refresh_token" => exchange_refresh_token(&request, &oauth).await?,
        _ => return Err(laravel::abort(400)),
    };

    Ok(Json(response))
}

async fn exchange_authorization_code(request: &TokenRequest, oauth: &OAuth) -> laravel::Result<TokenResponse> {
    let redirect_uri = request.redirect_uri.as_deref().ok_or_else(|| laravel::abort(400))?;
    let code_value = request.code.as_deref().ok_or_else(|| laravel::abort(400))?;
    let verifier = request.code_verifier.as_deref().ok_or_else(|| laravel::abort(400))?;
    if redirect_uri != oauth.redirect_uri
        || !(43..=128).contains(&verifier.len())
        || !verifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte))
    {
        return Err(laravel::abort(400));
    }

    let Some(code) =
        OAuthAuthorizationCode::first_where(OAuthAuthorizationCode::code_hash.eq(hash_code(code_value))).await?
    else {
        return Err(laravel::abort(400));
    };

    if code.client_id != request.client_id
        || code.redirect_uri != redirect_uri
        || code.expires_at <= laravel::now().timestamp()
    {
        return Err(laravel::abort(400));
    }

    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    if challenge != code.code_challenge {
        return Err(laravel::abort(400));
    }

    let user_id = code.user_id;
    let scope = code.scope.clone();
    let client_id = code.client_id.clone();
    code.delete().await?;
    let user = User::find_or_fail(user_id).await?;
    issue_token_pair(&user, &client_id, scope, None, None, oauth).await
}

async fn exchange_refresh_token(request: &TokenRequest, oauth: &OAuth) -> laravel::Result<TokenResponse> {
    let presented_token = request.refresh_token.as_deref().ok_or_else(|| laravel::abort(400))?;
    let token_hash = hash_code(presented_token);
    let result = db::transaction(async |_| {
        let Some(mut stored) = OAuthRefreshToken::query()
            .filter(OAuthRefreshToken::token_hash.eq(token_hash.clone()))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(None);
        };

        if stored.client_id != request.client_id {
            return Ok(None);
        }

        if stored.revoked_at.is_some() {
            revoke_family(&stored.family_id).await?;
            return Ok(None);
        }

        let Some(user) = User::find(stored.user_id).await? else {
            revoke_family(&stored.family_id).await?;
            return Ok(None);
        };

        if stored.expires_at <= laravel::now().timestamp() || stored.token_version != user.token_version {
            revoke_family(&stored.family_id).await?;
            return Ok(None);
        }

        let response = issue_token_pair(
            &user,
            &stored.client_id,
            stored.scope.clone(),
            Some(stored.family_id.clone()),
            Some(stored.expires_at.clone()),
            oauth,
        )
        .await?;
        let now = laravel::now();
        update!(stored { revoked_at: Some(now) }).await?;

        Ok(Some(response))
    })
    .await?;

    result.ok_or_else(|| laravel::abort(400))
}

async fn revoke_family(family_id: &str) -> laravel::Result<()> {
    let mut tokens = OAuthRefreshToken::query()
        .filter(OAuthRefreshToken::family_id.eq(family_id))
        .get()
        .await?;
    let now = laravel::now();
    for token in &mut tokens {
        if token.revoked_at.is_none() {
            update!(token {
                revoked_at: Some(now.clone())
            })
            .await?;
        }
    }

    Ok(())
}

async fn issue_token_pair(
    user: &User,
    client_id: &str,
    scope: String,
    family_id: Option<String>,
    family_expiry: Option<laravel::time::Timestamp>,
    oauth: &OAuth,
) -> laravel::Result<TokenResponse> {
    let refresh_token = random_token();
    let token_hash = hash_code(&refresh_token);
    let family_id = family_id.unwrap_or_else(|| token_hash.clone());
    let expires_at = family_expiry.unwrap_or_else(|| (laravel::now() + REFRESH_TOKEN_LIFETIME).into());
    let refresh_expires_in = expires_at
        .as_second()
        .saturating_sub(laravel::now().timestamp().as_second())
        .max(0) as u64;
    create!(OAuthRefreshToken {
        token_hash,
        family_id,
        user_id: user.id,
        client_id: client_id.to_owned(),
        scope: scope.clone(),
        token_version: user.token_version,
        expires_at,
        revoked_at: None,
    })
    .await?;

    let secret = oauth
        .jwt_secret
        .as_deref()
        .filter(|secret| secret.len() >= 32)
        .ok_or_else(|| laravel::abort(500))?;
    let now = laravel::now();
    let expires_at = now.clone() + ACCESS_TOKEN_LIFETIME;
    let claims = AccessTokenClaims {
        iss: oauth.issuer.clone(),
        aud: "focus-api".to_owned(),
        sub: user.id.to_string(),
        exp: expires_at.timestamp().as_second() as usize,
        iat: now.timestamp().as_second() as usize,
        jti: random_token(),
        scope: scope.clone(),
        token_version: user.token_version,
    };
    let mut header = Header::new(Algorithm::HS256);
    header.typ = Some("at+jwt".to_owned());
    let key = EncodingKey::from_secret(secret.as_bytes()).map_err(|_| laravel::abort(500))?;
    let access_token = encode(&header, &claims, &key).map_err(|_| laravel::abort(500))?;

    Ok(TokenResponse {
        access_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_LIFETIME.as_secs(),
        refresh_token,
        refresh_expires_in,
        scope,
    })
}

fn hash_code(code: &str) -> String {
    hex::encode(Sha256::digest(code.as_bytes()))
}

fn random_token() -> String {
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
