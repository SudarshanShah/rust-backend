use ::config::Config;
use ::config::ConfigError;
use ::config::Environment;
use ::config::File;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub auth: AuthConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
}

impl AppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        Config::builder()
            // 1. Start with defaults
            .set_default("server.host", "0.0.0.0")?
            .set_default("server.port", "3000")?
            .set_default("database.max_connections", "5")?
            // 2. Layer on top: config file
            .add_source(File::with_name("config").required(false))
            // 3. Layer on top: environment variables (highest priority)
            // prefix APP_ means APP_DATABASE__URL maps to database.url
            .add_source(
                Environment::with_prefix("APP")
                    .separator("_")
                    .try_parsing(true),
            )
            .build()?
            .try_deserialize()
    }

    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}