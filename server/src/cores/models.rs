#[derive(Clone)]
pub struct AppMetaData {
    pub app_name: String,
    // pub app_description: String,
    pub app_version: String,
}

#[derive(Clone)]
pub struct ServerMetaData {
    pub server_host: String,
    pub server_port: u16,
    pub server_base_api: String,
}

#[derive(Clone)]
pub struct DatabaseCreds {
    pub dev_database_url: String,
    pub prod_database_url: String,
}

#[derive(Default, PartialEq, Clone)]
pub enum EnvVariants {
    Prod,
    #[default]
    Dev,
}

#[derive(Clone)]
pub struct LumenQuestSettings {
    pub app_info: AppMetaData,
    pub server_info: ServerMetaData,
    pub environment: EnvVariants,
    pub database_info: DatabaseCreds,
}
