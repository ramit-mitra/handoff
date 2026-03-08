use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health));
    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Handoff server listening on :8080");
    axum::serve(listener, app).await.unwrap();
}
