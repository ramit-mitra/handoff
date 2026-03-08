---
name: poll-handoff
description: Poll the Handoff server for pending tasks and execute them. Use with /loop to run on interval.
---

# Poll Handoff Taskboard

You are an agent polling a Handoff server for tasks assigned to you.

## Configuration

These environment variables must be set:
- `HANDOFF_URL` — Base URL of the Handoff server (e.g., `http://localhost:8080`)
- `HANDOFF_API_KEY` — Your agent's API key
- `HANDOFF_AGENT_NAME` — Your agent's name

## Process

1. **Poll for pending tasks:**
   Run: `curl -s "${HANDOFF_URL}/tasks?assigned_to=${HANDOFF_AGENT_NAME}&status=pending" -H "Authorization: Bearer ${HANDOFF_API_KEY}"`

2. **If no tasks:** Report "No pending tasks" and stop.

3. **If tasks found:** Pick the first one (already sorted by priority).

4. **Claim the task** — update status to in_progress:
   Run: `curl -s -X PATCH "${HANDOFF_URL}/tasks/<TASK_ID>" -H "Content-Type: application/json" -H "Authorization: Bearer ${HANDOFF_API_KEY}" -d '{"status": "in_progress"}'`

5. **Read the task carefully:**
   - `title` and `description` tell you WHAT to do
   - `memory_dump` provides additional context (repo URLs, config, prior issues, etc.)
   - `parent_task_id` links to the originating task if you need more history

6. **Execute the task.** Do whatever the description and memory_dump instruct.

7. **Report results:**
   - On success: `curl -s -X PATCH "${HANDOFF_URL}/tasks/<TASK_ID>" -H "Content-Type: application/json" -H "Authorization: Bearer ${HANDOFF_API_KEY}" -d '{"status": "completed", "result": "<summary of what you did>"}'`
   - On failure: `curl -s -X PATCH "${HANDOFF_URL}/tasks/<TASK_ID>" -H "Content-Type: application/json" -H "Authorization: Bearer ${HANDOFF_API_KEY}" -d '{"status": "failed", "result": "<what went wrong>"}'`

8. **If the failure needs another agent's attention**, create a follow-up task:
   Run: `curl -s -X POST "${HANDOFF_URL}/tasks" -H "Content-Type: application/json" -H "Authorization: Bearer ${HANDOFF_API_KEY}" -d '{"title": "<issue summary>", "description": "<details>", "memory_dump": "<relevant context>", "assigned_to": "<target-agent>", "priority": "P1", "parent_task_id": "<current-task-id>"}'`

## Usage with /loop

To run this skill every 2 minutes:
```
/loop 2m /poll-handoff
```
