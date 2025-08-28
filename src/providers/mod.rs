use std::collections::HashMap;

// ===== Provider config =====
#[derive(Clone)]
pub struct Provider {
    pub name: &'static str,
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub userinfo_url: Option<&'static str>, // Some providers (Google OIDC) have userinfo
    pub default_scopes: &'static [&'static str],
    pub client_id_env: &'static str,
    pub client_secret_env: &'static str,
}

fn google_provider() -> Provider {
    Provider {
        name: "google",
        auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
        token_url: "https://oauth2.googleapis.com/token",
        userinfo_url: Some("https://openidconnect.googleapis.com/v1/userinfo"),
        default_scopes: &["openid", "email", "profile"],
        client_id_env: "GOOGLE_CLIENT_ID",
        client_secret_env: "GOOGLE_CLIENT_SECRET",
    }
}

fn github_provider() -> Provider {
    Provider {
        name: "github",
        auth_url: "https://github.com/login/oauth/authorize",
        token_url: "https://github.com/login/oauth/access_token",
        userinfo_url: Some("https://api.github.com/user"),
        default_scopes: &["read:user", "user:email"],
        client_id_env: "GITHUB_CLIENT_ID",
        client_secret_env: "GITHUB_CLIENT_SECRET",
    }
}

pub fn get_providers() -> HashMap<&'static str, Provider> {
    let mut providers = HashMap::new();
    providers.insert("google", google_provider());
    providers.insert("github", github_provider());
    providers
}
