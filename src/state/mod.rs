use crate::providers::Provider;
use reqwest::Client as HttpClient;
use std::collections::HashMap;

#[derive(Clone)]
pub struct AppState {
    pub providers: HashMap<&'static str, Provider>,
    pub http: HttpClient,
    // Your app's public base URL must match registered redirect URIs
    pub public_base: String, // e.g., "https://your.app" or "http://localhost:3000"
    pub cookie_secure: bool, // true in production (https)
}
