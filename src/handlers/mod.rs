use crate::auth::{build_client, fetch_userinfo, AuthError};
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    response::{IntoResponse, Redirect},
    Json,
};
use oauth2::{AuthorizationCode, CsrfToken, PkceCodeChallenge, TokenResponse};
use serde::Deserialize;
use std::sync::Arc;
use time::Duration;
use tower_cookies::{Cookie, Cookies};
use uuid::Uuid;

// ===== Routes =====

/// Handler for the login route, e.g., `/login/google`.
/// This route starts the OAuth2 flow.
pub async fn login(
    State(app): State<Arc<AppState>>,
    Path(provider_key): Path<String>,
    cookies: Cookies,
) -> Result<impl IntoResponse, AuthError> {
    // 1. Look up the provider configuration based on the URL path.
    let provider = app.providers.get(provider_key.as_str()).ok_or(AuthError::UnknownProvider)?;

    let client = build_client(&app, provider)?;

    // 2. Generate a PKCE (Proof Key for Code Exchange) challenge.
    // This helps prevent authorization code interception attacks.
    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    // 3. Generate a CSRF (Cross-Site Request Forgery) token.
    // This is used to prevent CSRF attacks.
    let state = CsrfToken::new(Uuid::new_v4().to_string());

    // 4. Store the PKCE verifier and CSRF token in a secure, short-lived cookie.
    // This cookie will be used to verify the callback request from the provider.
    let bundle = format!("{}:{}", state.secret(), pkce_verifier.secret());
    let cookie = Cookie::build((format!("oauth2_{}", provider.name), bundle))
        .http_only(true)
        .same_site(tower_cookies::cookie::SameSite::Lax)
        .secure(app.cookie_secure)
        .path("/")
        .max_age(Duration::minutes(10))
        .build();
    cookies.add(cookie);

    // 5. Build the authorization URL for the provider.
    // This URL includes the client ID, scopes, redirect URI, PKCE challenge, and state token.
    let mut req = client.authorize_url(|| state.clone()).set_pkce_challenge(pkce_challenge);
    for s in provider.default_scopes {
        req = req.add_scope(oauth2::Scope::new((*s).to_string()));
    }
    let (auth_url, _state) = req.url();

    // 6. Redirect the user's browser to the provider's authorization URL.
    Ok(Redirect::to(auth_url.as_ref()))
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Handler for the callback route, e.g., `/auth/callback/google`.
/// This route is called by the OAuth provider after the user has authenticated.
pub async fn callback(
    State(app): State<Arc<AppState>>,
    Path(provider_key): Path<String>,
    Query(q): Query<CallbackQuery>,
    cookies: Cookies,
) -> Result<impl IntoResponse, AuthError> {
    // 7. Look up the provider configuration.
    let provider = app.providers.get(provider_key.as_str()).ok_or(AuthError::UnknownProvider)?;
    if let Some(e) = &q.error {
        return Err(AuthError::OAuth2(format!("provider returned error: {e}")));
    }
    // The provider should return an authorization code and the state token.
    let code = q.code.as_ref().ok_or(AuthError::MissingCodeOrState)?;
    let state = q.state.as_ref().ok_or(AuthError::MissingCodeOrState)?;

    // 8. Load the PKCE verifier and CSRF token from the cookie set in the login step.
    let cookie_name = format!("oauth2_{}", provider.name);
    let saved = cookies.get(&cookie_name).ok_or(AuthError::StateMismatch)?.to_owned();
    // The cookie is single-use, so we remove it immediately.
    cookies.remove(Cookie::from(cookie_name));
    let parts: Vec<&str> = saved.value().splitn(2, ':').collect();
    // 9. Verify that the CSRF token from the provider matches the one from the cookie.
    if parts.len() != 2 || parts[0] != state {
        return Err(AuthError::StateMismatch);
    }
    let pkce_verifier = oauth2::PkceCodeVerifier::new(parts[1].to_string());

    let client = build_client(&app, provider)?;

    // 10. Exchange the authorization code for an access token.
    // This is a secure server-to-server request.
    let token = client
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .set_pkce_verifier(pkce_verifier)
        .request_async(oauth2::reqwest::async_http_client)
        .await
        .map_err(|e| AuthError::OAuth2(format!("{e}")))?;

    // 11. Use the access token to fetch the user's information from the provider.
    let user = fetch_userinfo(&app, provider, token.access_token().secret()).await?;

    // 12. At this point, the user is authenticated.
    // TODO: Upsert into your DB:
    //  - Find existing account by provider_id (e.g., "google:sub") or by email
    //  - If email matches an existing account, link this provider
    //  - Create a signed session cookie / JWT, redirect to app
    Ok(Json(user))
}
