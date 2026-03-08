# Handoff

A lightweight HTTP API server (Rust + SQLite) for coordinating tasks between decentralized Claude Code agents.

## How it works

```
+---------------+                +--------------------+
|   Dev Agent   |--- polls ----->|                    |
|   (local)     |<-- creates ----|  Handoff Server    |
+---------------+    tasks for   |  (Rust + Axum)     |
                                 |                    |
+---------------+                |  +------------+    |
|   Ops Agent   |--- polls ----->|  |   SQLite   |    |
|   (server)    |<-- creates ----|  +------------+    |
+---------------+    tasks for   +--------------------+
```

- Each agent registers and gets an API key
- Agents poll their own taskboard for pending tasks
- Completing a task can create new tasks on other agents' boards
- Supports both pipeline (A→B→C) and hub-and-spoke workflows

## Setup

```bash
cargo build --release
./target/release/handoff
```

### Environment variables

| Variable | Default | Description |
|---|---|---|
| `HANDOFF_PORT` | `8080` | Server listen port |
| `HANDOFF_DB_PATH` | `./handoff.db` | SQLite file path |
| `HANDOFF_ID_LENGTH` | `7` | Task ID length (lowercase alphanumeric) |
| `HANDOFF_ADMIN_SECRET` | *(required)* | Secret for agent registration/listing |

## API

### Agents (admin secret required)

```bash
# Register an agent (returns API key)
curl -X POST localhost:8080/agents \
  -H 'Content-Type: application/json' \
  -H 'X-Admin-Secret: your-admin-secret' \
  -d '{"name": "dev-agent"}'

# List all agents
curl localhost:8080/agents \
  -H 'X-Admin-Secret: your-admin-secret'
```

### Tasks (auth required)

Pass `Authorization: Bearer <api_key>` on all task endpoints.

```bash
# Create a task
curl -X POST localhost:8080/tasks \
  -H 'Authorization: Bearer <key>' \
  -H 'Content-Type: application/json' \
  -d '{
    "title": "Deploy project-x v1.2.0",
    "description": "Download latest release and deploy",
    "memory_dump": "{\"repo\": \"ramit/project-x\", \"release_tag\": \"v1.2.0\"}",
    "assigned_to": "ops-agent",
    "priority": "P0"
  }'

# Poll for pending tasks
curl "localhost:8080/tasks?assigned_to=ops-agent&status=pending" \
  -H 'Authorization: Bearer <key>'

# Get a single task
curl localhost:8080/tasks/<id> \
  -H 'Authorization: Bearer <key>'

# Update a task
curl -X PATCH localhost:8080/tasks/<id> \
  -H 'Authorization: Bearer <key>' \
  -H 'Content-Type: application/json' \
  -d '{"status": "completed", "result": "Deployed successfully"}'
```

### Task fields

| Field | Type | Description |
|---|---|---|
| `id` | string | Auto-generated lowercase alphanumeric ID |
| `title` | string | Short description |
| `description` | string | Detailed instructions |
| `memory_dump` | string | Freeform context (JSON, text) from the creating agent |
| `assigned_to` | string | Target agent name |
| `created_by` | string | Creating agent name (set from auth) |
| `status` | string | `pending`, `in_progress`, `completed`, `failed` |
| `priority` | string | `P0`, `P1`, `P2` |
| `parent_task_id` | string? | Links to the task that spawned this one |
| `result` | string? | Output/notes from the agent when done |

## Claude Code polling skill

A reference skill is provided at `examples/poll-handoff-skill.md`. Set these environment variables:

```bash
export HANDOFF_URL=http://localhost:8080
export HANDOFF_API_KEY=hnd_...
export HANDOFF_AGENT_NAME=ops-agent
```

Then run on a loop:

```
/loop 2m /poll-handoff
```

## Example workflow

1. Dev agent finishes a feature, creates a GitHub release
2. Dev agent creates a task for ops-agent with repo URL, release tag, and health endpoint in `memory_dump`
3. Ops agent polls, picks up the task, deploys the binary, runs health checks
4. If healthy → marks task `completed`
5. If issues → marks task `failed`, creates a new task on dev-agent's board with error details
6. Dev agent picks up the issue and fixes it
