use crate::cores::models::LumenQuestSettings;
use axum::extract::State;
use std::sync::Arc;

pub async fn healthz(State(shared_settings): State<Arc<LumenQuestSettings>>) -> String {
    let app_name = &shared_settings.app_info.app_name;
    let app_version = &shared_settings.app_info.app_version;

    format!(
        "App: {} v{} 
    Status: Healthy!!",
        app_name, app_version
    )
}
