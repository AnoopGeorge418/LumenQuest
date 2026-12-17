// registering modules
mod cores;
mod features;
mod infras;

// importing files from registered modules
use axum::Router;
use cores::models::LumenQuestSettings;
use dotenvy::dotenv;
use features::health::route::health_route;
use std::sync::Arc;

// use crate::features::bible::route::bible_routes; // for sharing states safely

#[tokio::main]
async fn main() {
    // load the .env file at startup
    // ignores if no .env in production
    dotenv().ok();

    // load settings using your custom config function
    // wrap it in an Arc so it can be shared across async tasks/handlers cheaply
    let settings = Arc::new(LumenQuestSettings::load_vars());

    // extract vars from settings before moving ownership to Arc
    let host = settings.server_info.server_host.clone();
    let port = settings.server_info.server_port;
    let base_api = settings.server_info.server_base_api.clone();

    // address for server
    let address = format!("{}:{}", host, port);

    // axum app router instance with shared state
    let app = Router::new()
        .nest(&base_api, health_route())
        // .nest(&base_api, bible_routes())
        .with_state(settings);

    // starting server with hyper
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    println!("Server running on http://localhost:{}", port);
    println!(
        "Health check available at http://localhost:5000{}/healthz",
        base_api
    );
    axum::serve(listener, app).await.unwrap();
}
