use std::sync::OnceLock;

static BEARER_TOKEN: OnceLock<String> = OnceLock::new();

pub fn init_token() {
    BEARER_TOKEN.get_or_init(|| {
        std::env::var("SYSRUST_TOKEN")
            .unwrap_or_else(|_| "your-secret-token-here".to_string())
    });
}

pub fn get_token() -> &'static str {
    BEARER_TOKEN.get().expect("Token not initialized")
}
