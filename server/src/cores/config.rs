use crate::cores::models::{
    AppMetaData, DatabaseCreds, EnvVariants, LumenQuestSettings, ServerMetaData,
};

/// custom App configurations
/// reads and return's env variables from .env file
/// returns database connection string based on 'environment'
impl LumenQuestSettings {
    /// load env vars from .env file
    /// raw config vars
    pub fn load_vars() -> Self {
        let app_data = AppMetaData {
            app_name: String::from("LumenQuest"),
            _app_description: String::from("A book reading app"),
            app_version: String::from("0.1.0"),
        };

        let server_data = ServerMetaData {
            server_host: String::from("0.0.0.0"),
            server_port: 5000,
            server_base_api: String::from("/api/v1"),
        };

        let dev_db_url = std::env::var("DEV_DATABASE_URL")
            .unwrap_or_else(|_| String::from("default dev database connection string"));
        let prod_db_url = std::env::var("PROD_DATABASE_URL")
            .unwrap_or_else(|_| String::from("default prod database connection string"));

        let database_creds = DatabaseCreds {
            dev_database_url: dev_db_url,
            prod_database_url: prod_db_url,
        };

        // load and parse environment string into EnvVariants enum
        let env_val = std::env::var("ENVIRONMENT").unwrap_or_else(|_| String::from("dev"));
        let environment_val = match env_val.to_lowercase().as_str() {
            "prod" | "production" => EnvVariants::Prod,
            _ => EnvVariants::Dev, // default
        };

        LumenQuestSettings {
            app_info: app_data,
            server_info: server_data,
            environment: environment_val,
            database_info: database_creds,
        }
    }

    /// return database url based on environment variant
    /// - if env=dev -> dev_db_url
    /// - if env=prod -> prod_db_url
    #[allow(dead_code)]
    pub fn switch_db_on_active_env(&self) -> &str {
        match self.environment {
            EnvVariants::Dev => &self.database_info.dev_database_url,
            EnvVariants::Prod => &self.database_info.prod_database_url,
        }
    }
}
