use config::{Config, Environment};

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Settings {
    pub serpapi_api_key: String,
    pub openai_api_key: String,
}

impl Settings {
    pub fn new() -> Result<Self, config::ConfigError> {
        // Load environment variables from .env file
        dotenvy::dotenv().ok();

        // Build config from environment variables
        let settings = Config::builder()
            .add_source(Environment::default())
            .build()?;

        // Deserialize into Settings struct
        settings.try_deserialize()
    }
}