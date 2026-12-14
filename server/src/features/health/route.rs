use crate::cores::models::LumenQuestSettings;
use crate::features::health::handler::healthz;
use axum::{Router, routing};
use std::sync::Arc;

pub fn health_route() -> Router<Arc<LumenQuestSettings>> {
    Router::new().route("/healthz", routing::get(healthz))
}
