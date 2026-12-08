use crate::features::health::handler::healthz;
use axum::{Router, routing};

pub fn health_route() -> Router {
    Router::new().route("/api/v1/healthz", routing::get(healthz))
}
