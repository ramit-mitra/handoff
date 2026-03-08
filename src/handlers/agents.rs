use axum::{extract::State, http::StatusCode, Json};
use sqlx::SqlitePool;

use crate::models::{Agent, CreateAgentRequest, CreateAgentResponse, generate_api_key};

pub async fn create_agent(
    State(pool): State<SqlitePool>,
    Json(req): Json<CreateAgentRequest>,
) -> Result<(StatusCode, Json<CreateAgentResponse>), (StatusCode, String)> {
    let api_key = generate_api_key();

    sqlx::query("INSERT INTO agents (name, api_key) VALUES (?, ?)")
        .bind(&req.name)
        .bind(&api_key)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::CONFLICT, format!("Agent already exists: {}", e)))?;

    Ok((
        StatusCode::CREATED,
        Json(CreateAgentResponse {
            name: req.name,
            api_key,
        }),
    ))
}

pub async fn list_agents(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<Agent>>, (StatusCode, String)> {
    let agents = sqlx::query_as::<_, Agent>("SELECT name, api_key, created_at FROM agents")
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(agents))
}
