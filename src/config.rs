use std::{env, net::SocketAddr};

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub environment: String,
    pub host: String,
    pub port: u16,
    pub cors_origin: String,
    pub request_body_limit_bytes: usize,
    pub rust_log: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            environment: "local".to_owned(),
            host: "0.0.0.0".to_owned(),
            port: 8080,
            cors_origin: "*".to_owned(),
            request_body_limit_bytes: 1_048_576,
            rust_log: "axum_monolithic_boilerplate=debug,tower_http=debug".to_owned(),
        }
    }
}

impl AppConfig {
    #[must_use]
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let defaults = Self::default();

        Self {
            environment: get_env("APP_ENV", defaults.environment),
            host: get_env("APP_HOST", defaults.host),
            port: env::var("APP_PORT")
                .ok()
                .and_then(|value| value.parse::<u16>().ok())
                .unwrap_or(defaults.port),
            cors_origin: get_env("CORS_ORIGIN", defaults.cors_origin),
            request_body_limit_bytes: env::var("REQUEST_BODY_LIMIT_BYTES")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(defaults.request_body_limit_bytes),
            rust_log: get_env("RUST_LOG", defaults.rust_log),
        }
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, std::net::AddrParseError> {
        format!("{}:{}", self.host, self.port).parse()
    }
}

fn get_env(key: &str, default: String) -> String {
    env::var(key).unwrap_or(default)
}
