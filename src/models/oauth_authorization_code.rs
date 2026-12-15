use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

#[model]
pub struct OAuthAuthorizationCode {
    pub id: Ulid,
    pub code_hash: String,
    pub user_id: u64,
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub scope: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
