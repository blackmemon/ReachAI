//! Server settings read from environment variables. No secret has a default.

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub listen: String,
    /// Public address of the app, used for OAuth redirect addresses and cookies.
    pub base_url: String,
    /// 32-byte key (hex, 64 characters) used to encrypt provider keys and tokens.
    pub master_key_hex: String,
    pub storage_dir: String,
    pub static_dir: String,
    pub secure_cookies: bool,
    pub session_hours: i64,
    pub idle_minutes: i64,
}

fn need(k: &str) -> Result<String, String> {
    std::env::var(k).map_err(|_| format!("environment variable {k} is not set"))
}
fn or(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let c = Config {
            database_url: need("REACHAI_DATABASE_URL")?,
            listen: or("REACHAI_LISTEN", "127.0.0.1:8080"),
            base_url: or("REACHAI_BASE_URL", "http://127.0.0.1:8080"),
            master_key_hex: need("REACHAI_MASTER_KEY")?,
            storage_dir: or("REACHAI_STORAGE_DIR", "./data"),
            static_dir: or("REACHAI_STATIC_DIR", "./dist"),
            secure_cookies: or("REACHAI_SECURE_COOKIES", "true") != "false",
            session_hours: 24,
            idle_minutes: 120,
        };
        if c.master_key_hex.len() != 64 || !c.master_key_hex.chars().all(|x| x.is_ascii_hexdigit())
        {
            return Err("REACHAI_MASTER_KEY must be 64 hex characters (32 bytes)".into());
        }
        Ok(c)
    }
}

pub fn oauth_client(provider_family: &str) -> Option<(String, String)> {
    let p = provider_family.to_uppercase();
    let id = std::env::var(format!("REACHAI_OAUTH_{p}_CLIENT_ID")).ok()?;
    let secret = std::env::var(format!("REACHAI_OAUTH_{p}_CLIENT_SECRET")).ok()?;
    if id.is_empty() || secret.is_empty() {
        None
    } else {
        Some((id, secret))
    }
}
