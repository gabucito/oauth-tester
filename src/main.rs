use axum::{
    routing::get, Router,
};
use reqwest::Client as HttpClient;
use std::{net::SocketAddr, sync::Arc};
use tower_cookies::CookieManagerLayer;

mod auth;
mod handlers;
mod providers;
mod state;

use handlers::{callback, login};
use providers::get_providers;
use state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    // Load config (env or your config system)
    let public_base = std::env::var("PUBLIC_BASE").unwrap_or_else(|_| "http://localhost:3000".into());
    let cookie_secure = std::env::var("COOKIE_SECURE").ok().map(|v| v == "1").unwrap_or(false);

    let providers = get_providers();

    let state = Arc::new(AppState {
        providers,
        http: HttpClient::new(),
        public_base,
        cookie_secure,
    });

    let app = Router::new()
        .route("/login/:provider", get(login))
        .route("/auth/callback/:provider", get(callback))
        .with_state(state)
        .layer(CookieManagerLayer::new());

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}
