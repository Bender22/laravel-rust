use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

#[model]
pub struct OAuthRefreshToken {
    pub id: Ulid,
    pub token_hash: String,
    pub family_id: String,
    pub user_id: u64,
    pub client_id: String,
    pub scope: String,
    pub token_version: i32,
    pub expires_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
