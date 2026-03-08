use rand::Rng;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Agent {
    pub name: String,
    pub api_key: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub memory_dump: String,
    pub assigned_to: String,
    pub created_by: String,
    pub status: String,
    pub priority: String,
    pub parent_task_id: Option<String>,
    pub result: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub memory_dump: Option<String>,
    pub assigned_to: String,
    pub priority: Option<String>,
    pub parent_task_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub status: Option<String>,
    pub result: Option<String>,
    pub memory_dump: Option<String>,
    pub assigned_to: Option<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TaskQuery {
    pub assigned_to: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAgentRequest {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CreateAgentResponse {
    pub name: String,
    pub api_key: String,
}

pub fn generate_id() -> String {
    let length: usize = env::var("HANDOFF_ID_LENGTH")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(7);

    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789".chars().collect();
    let mut rng = rand::thread_rng();
    (0..length).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
}

pub fn generate_api_key() -> String {
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789".chars().collect();
    let mut rng = rand::thread_rng();
    let key: String = (0..32).map(|_| chars[rng.gen_range(0..chars.len())]).collect();
    format!("hnd_{}", key)
}
