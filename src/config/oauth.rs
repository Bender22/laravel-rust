use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct OAuth {
    #[env("OAUTH_CLIENT_ID", default = "focus-web")]
    pub client_id: String,
    #[env("OAUTH_REDIRECT_URI", default = "http://localhost:8000/oauth/callback")]
    pub redirect_uri: String,
    #[env("JWT_SECRET")]
    pub jwt_secret: Option<String>,
    #[env("JWT_ISSUER", default = "http://localhost:8000")]
    pub issuer: String,
}
