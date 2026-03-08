mod auth;
mod db;
mod handlers;
mod models;

use axum::{Router, routing::get, routing::post};
use tokio::net::TcpListener;
use std::env;

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let pool = db::init_pool().await;
    let port = env::var("HANDOFF_PORT").unwrap_or_else(|_| "8080".to_string());

    let app = Router::new()
        .route("/health", get(health))
        .route("/agents", post(handlers::agents::create_agent).get(handlers::agents::list_agents))
        .with_state(pool);

    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Handoff server listening on :{}", port);
    axum::serve(listener, app).await.unwrap();
}
