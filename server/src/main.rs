// registering modules
mod features;

// importing files from modules
use axum::Router;
use features::health::route::health_route;

#[tokio::main]
async fn main() {
    let app = Router::new().merge(health_route());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    println!("Server running on http://localhost:5000");
    println!("Health check available at http://localhost:5000/api/v1/healthz");
    axum::serve(listener, app).await.unwrap();
}
