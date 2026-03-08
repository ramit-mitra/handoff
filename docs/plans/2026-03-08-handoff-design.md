# Handoff — Design Document

A lightweight HTTP API server (Rust + SQLite) for coordinating tasks between decentralized Claude Code agents.

## Problem

AI coding agents working on long-running projects need to hand off work to each other. A local dev agent builds and releases code; a server ops agent deploys and validates it; issues flow back to the dev agent. There's no simple coordination layer for this.

## Architecture

```
+-------------+     polls      +------------------+
|  Dev Agent  | ------------>  |                  |
|  (local)    | <------------  |  Handoff Server  |
+-------------+   creates      |  (Rust + Axum)   |
                  tasks for    |                  |
+-------------+     polls      |  +----------+    |
|  Ops Agent  | ------------>  |  |  SQLite  |    |
|  (server)   | <------------  |  +----------+    |
+-------------+                +------------------+
```

- Agents authenticate with static API keys (one per agent)
- Each agent polls its own taskboard for pending tasks
- Completing a task can create new tasks on other agents' boards
- Workflow can be linear (pipeline) or hub-and-spoke (direct assignment)

## Tech Stack

- **Language**: Rust
- **Web framework**: Axum
- **Database**: SQLite (via rusqlite or sqlx)
- **Auth**: Static API keys per agent

## API Endpoints

| Method  | Endpoint                          | Description                              |
|---------|-----------------------------------|------------------------------------------|
| `POST`  | `/agents`                         | Register a new agent (returns API key)   |
| `GET`   | `/agents`                         | List all agents                          |
| `POST`  | `/tasks`                          | Create a task (assign to an agent)       |
| `GET`   | `/tasks?assigned_to=&status=`     | Query tasks (agents poll this)           |
| `GET`   | `/tasks/{id}`                     | Get single task                          |
| `PATCH` | `/tasks/{id}`                     | Update task (status, result, memory_dump)|

## Task Schema

```json
{
  "id": "a1b2c3d",
  "title": "Deploy project-x v1.2.0",
  "description": "Download latest release and deploy to /opt/project-x",
  "memory_dump": "{\"repo\": \"ramit/project-x\", \"release_tag\": \"v1.2.0\"}",
  "assigned_to": "ops-agent",
  "created_by": "dev-agent",
  "status": "pending",
  "priority": "P1",
  "parent_task_id": null,
  "result": null,
  "created_at": "2026-03-08T12:00:00Z",
  "updated_at": "2026-03-08T12:00:00Z"
}
```

### Field Details

- **id**: Lowercase alphanumeric, default 7 characters, configurable via `HANDOFF_ID_LENGTH` env var
- **status**: `pending` | `in_progress` | `completed` | `failed`
- **priority**: `P0` | `P1` | `P2`
- **memory_dump**: Freeform text/JSON. The creating agent dumps relevant context here (repo URLs, release tags, health endpoints, prior issues). The receiving agent reads this for additional context beyond the description.
- **parent_task_id**: Optional. Links to the task that spawned this one, enabling traceability across agent handoffs.

## Authentication

- Agent registration (`POST /agents`) and listing (`GET /agents`) require an admin secret via `X-Admin-Secret` header, matching the `HANDOFF_ADMIN_SECRET` env var
- Each agent gets a static API key at registration via `POST /agents`
- Key is passed via `Authorization: Bearer <key>` header on all task endpoints
- Server validates the key and identifies the calling agent from it

## Configuration (Environment Variables)

| Variable            | Default        | Description        |
|---------------------|----------------|--------------------|
| `HANDOFF_PORT`         | `8080`         | Server listen port                       |
| `HANDOFF_DB_PATH`      | `./handoff.db` | SQLite file path                         |
| `HANDOFF_ID_LENGTH`    | `7`            | Task ID length                           |
| `HANDOFF_ADMIN_SECRET` | *(required)*   | Secret for agent registration/listing    |

## Reference Skill

A Claude Code skill using the `/loop` feature to poll the server:

1. Poll `GET /tasks?assigned_to={agent}&status=pending` on interval
2. Pick highest priority task
3. Update status to `in_progress`
4. Present task description + memory_dump as context for Claude to act on
5. After completion, update status to `completed` or `failed` and write result back

This is a reference implementation — each agent's execution environment may differ, so the loop script serves as a starting point.

## Example Workflow

1. Dev agent finishes a feature, creates a GitHub release
2. Dev agent calls `POST /tasks` assigning a deploy task to ops-agent, with memory_dump containing repo, release tag, binary name, health endpoint
3. Ops agent polls, picks up the task, downloads the binary, deploys it, runs health checks
4. If healthy: ops agent updates task to `completed` with result summary
5. If issues: ops agent updates task to `failed` with error details, creates a new task on dev-agent's board with the issues in memory_dump
6. Dev agent picks up the issue task and fixes the problem
