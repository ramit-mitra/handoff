use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    Json,
};
use sqlx::SqlitePool;

use crate::auth::AgentIdentity;
use crate::models::{CreateTaskRequest, Task, TaskQuery, UpdateTaskRequest, generate_id};

pub async fn create_task(
    State(pool): State<SqlitePool>,
    Extension(agent): Extension<AgentIdentity>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), (StatusCode, String)> {
    let id = generate_id();
    let description = req.description.unwrap_or_default();
    let memory_dump = req.memory_dump.unwrap_or_default();
    let priority = req.priority.unwrap_or_else(|| "P1".to_string());

    // Validate priority
    if !["P0", "P1", "P2"].contains(&priority.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "Invalid priority. Must be P0, P1, or P2".to_string()));
    }

    // Validate assigned_to agent exists
    let agent_exists: Option<(String,)> =
        sqlx::query_as("SELECT name FROM agents WHERE name = ?")
            .bind(&req.assigned_to)
            .fetch_optional(&pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if agent_exists.is_none() {
        return Err((StatusCode::BAD_REQUEST, format!("Agent '{}' not found", req.assigned_to)));
    }

    sqlx::query(
        "INSERT INTO tasks (id, title, description, memory_dump, assigned_to, created_by, status, priority, parent_task_id)
         VALUES (?, ?, ?, ?, ?, ?, 'pending', ?, ?)"
    )
    .bind(&id)
    .bind(&req.title)
    .bind(&description)
    .bind(&memory_dump)
    .bind(&req.assigned_to)
    .bind(&agent.name)
    .bind(&priority)
    .bind(&req.parent_task_id)
    .execute(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn list_tasks(
    State(pool): State<SqlitePool>,
    Query(query): Query<TaskQuery>,
) -> Result<Json<Vec<Task>>, (StatusCode, String)> {
    let mut sql = "SELECT * FROM tasks WHERE 1=1".to_string();
    let mut binds: Vec<String> = Vec::new();

    if let Some(ref assigned_to) = query.assigned_to {
        sql.push_str(" AND assigned_to = ?");
        binds.push(assigned_to.clone());
    }
    if let Some(ref status) = query.status {
        sql.push_str(" AND status = ?");
        binds.push(status.clone());
    }

    sql.push_str(" ORDER BY CASE priority WHEN 'P0' THEN 0 WHEN 'P1' THEN 1 WHEN 'P2' THEN 2 END, created_at ASC");

    let mut q = sqlx::query_as::<_, Task>(&sql);
    for bind in &binds {
        q = q.bind(bind);
    }

    let tasks = q
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(tasks))
}

pub async fn get_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Task not found".to_string()))?;

    Ok(Json(task))
}

pub async fn update_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, (StatusCode, String)> {
    // Verify task exists
    let existing = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Task not found".to_string()))?;

    let status = req.status.unwrap_or(existing.status);
    let result = req.result.or(existing.result);
    let memory_dump = req.memory_dump.unwrap_or(existing.memory_dump);
    let assigned_to = req.assigned_to.unwrap_or(existing.assigned_to);
    let priority = req.priority.unwrap_or(existing.priority);

    if !["pending", "in_progress", "completed", "failed"].contains(&status.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "Invalid status".to_string()));
    }
    if !["P0", "P1", "P2"].contains(&priority.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "Invalid priority".to_string()));
    }

    sqlx::query(
        "UPDATE tasks SET status = ?, result = ?, memory_dump = ?, assigned_to = ?, priority = ?, updated_at = datetime('now') WHERE id = ?"
    )
    .bind(&status)
    .bind(&result)
    .bind(&memory_dump)
    .bind(&assigned_to)
    .bind(&priority)
    .bind(&id)
    .execute(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(task))
}
