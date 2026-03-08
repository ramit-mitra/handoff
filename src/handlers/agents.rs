use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use sqlx::SqlitePool;
use std::env;

use crate::models::{Agent, CreateAgentRequest, CreateAgentResponse, generate_api_key};

pub async fn create_agent(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Json(req): Json<CreateAgentRequest>,
) -> Result<(StatusCode, Json<CreateAgentResponse>), (StatusCode, String)> {
    let admin_secret = env::var("HANDOFF_ADMIN_SECRET")
        .map_err(|_| (StatusCode::FORBIDDEN, "HANDOFF_ADMIN_SECRET not configured on server".to_string()))?;

    let provided = headers
        .get("x-admin-secret")
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing X-Admin-Secret header".to_string()))?;

    if provided != admin_secret {
        return Err((StatusCode::UNAUTHORIZED, "Invalid admin secret".to_string()));
    }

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
    headers: HeaderMap,
) -> Result<Json<Vec<Agent>>, (StatusCode, String)> {
    let admin_secret = env::var("HANDOFF_ADMIN_SECRET")
        .map_err(|_| (StatusCode::FORBIDDEN, "HANDOFF_ADMIN_SECRET not configured on server".to_string()))?;

    let provided = headers
        .get("x-admin-secret")
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing X-Admin-Secret header".to_string()))?;

    if provided != admin_secret {
        return Err((StatusCode::UNAUTHORIZED, "Invalid admin secret".to_string()));
    }

    let agents = sqlx::query_as::<_, Agent>("SELECT name, api_key, created_at FROM agents")
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(agents))
}
