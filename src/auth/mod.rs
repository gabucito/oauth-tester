use crate::state::AppState;
use crate::providers::Provider;
use axum::{
    http::StatusCode,
    response::IntoResponse,
};
use oauth2::{
    basic::BasicClient, AuthUrl, ClientId, ClientSecret, RedirectUrl, TokenUrl,
};

use thiserror::Error;

// ===== Errors =====
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("unknown provider")]
    UnknownProvider,
    #[error("missing code/state in callback")]
    MissingCodeOrState,
    #[error("state mismatch")]
    StateMismatch,
    #[error("oauth2 error: {0}")]
    OAuth2(String),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
}

impl IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        let msg = self.to_string();
        (StatusCode::BAD_REQUEST, msg).into_response()
    }
}

// ===== Helpers =====
pub fn build_client(app: &AppState, p: &Provider) -> Result<BasicClient, AuthError> {
    let client_id = std::env::var(p.client_id_env).unwrap_or_default();
    let client_secret = std::env::var(p.client_secret_env).unwrap_or_default();

    if client_id.is_empty() || client_secret.is_empty() {
        return Err(AuthError::OAuth2(format!(
            "missing env {}/{}",
            p.client_id_env, p.client_secret_env
        )));
    }

    let redirect = format!("{}/auth/callback/{}", app.public_base, p.name);

    Ok(
        BasicClient::new(
            ClientId::new(client_id),
            Some(ClientSecret::new(client_secret)),
            AuthUrl::new(p.auth_url.to_string()).map_err(|e| AuthError::OAuth2(e.to_string()))?,
            Some(TokenUrl::new(p.token_url.to_string()).map_err(|e| AuthError::OAuth2(e.to_string()))?),
        )
        .set_redirect_uri(RedirectUrl::new(redirect).map_err(|e| AuthError::OAuth2(e.to_string()))?),
    )
}

pub async fn fetch_userinfo(
    app: &AppState,
    p: &Provider,
    access_token: &str,
) -> Result<serde_json::Value, AuthError> {
    if p.name == "github" {
        // GitHub requires a UA header; emails may require extra call to /user/emails
        let v = app
            .http
            .get(p.userinfo_url.unwrap())
            .header("Authorization", format!("Bearer {}", access_token))
            .header("User-Agent", "oauth2-axum-example")
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await?;
        return Ok(v);
    }

    if let Some(url) = p.userinfo_url {
        let v = app
            .http
            .get(url)
            .bearer_auth(access_token)
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await?;
        return Ok(v);
    }

    Err(AuthError::OAuth2("no userinfo endpoint configured".into()))
}


