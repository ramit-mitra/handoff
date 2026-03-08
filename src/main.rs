mod auth;
mod db;
mod handlers;
mod models;

use axum::{middleware, Router, routing::get, routing::post};
use tokio::net::TcpListener;
use std::env;

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let pool = db::init_pool().await;
    let port = env::var("HANDOFF_PORT").unwrap_or_else(|_| "8080".to_string());

    // Public routes (no auth required)
    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/agents", post(handlers::agents::create_agent).get(handlers::agents::list_agents));

    // Protected routes (auth required)
    let protected_routes = Router::new()
        .route("/tasks", post(handlers::tasks::create_task).get(handlers::tasks::list_tasks))
        .route("/tasks/{id}", get(handlers::tasks::get_task).patch(handlers::tasks::update_task))
        .layer(middleware::from_fn_with_state(pool.clone(), auth::auth_middleware));

    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(pool);

    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Handoff server listening on :{}", port);
    axum::serve(listener, app).await.unwrap();
}
