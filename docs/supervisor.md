# Multi-Workspace Supervisor

`agent-wiki` should keep one hidden `.agent-wiki/` workspace per project folder.
That keeps source inboxes, wiki markdown, job state, and config isolated per
project.

For users who want several project folders watched locally, the long-term
runtime should add a supervisor instead of asking them to manually manage many
daemon processes.

## Target Model

```text
agent-wiki supervisor
  registry: ~/.agent-wiki/workspaces.json
  project: /path/to/project-a
    workspace: /path/to/project-a/.agent-wiki
    watches:
      - .agent-wiki/sources/inbox
      - .agent-wiki/config
  project: /path/to/project-b
    workspace: /path/to/project-b/.agent-wiki
    watches:
      - .agent-wiki/sources/inbox
      - .agent-wiki/config
```

The supervisor owns local timing and file watching. Agents such as Codex and
Claude Code should call the CLI or MCP adapter for status, pending jobs, and
wiki operations, but they should not be responsible for keeping periodic sync
alive.

## Proposed CLI

```bash
agent-wiki workspace add /path/to/project
agent-wiki workspace remove /path/to/project
agent-wiki workspace list --json
agent-wiki supervisor run
agent-wiki supervisor status --json
```

The existing commands should continue to accept a project folder:

```bash
agent-wiki workspace init /path/to/project --json
agent-wiki sources scan /path/to/project --json
agent-wiki jobs next /path/to/project --json
```

## Registry Shape

```json
{
  "version": "v1",
  "workspaces": [
    {
      "project_root": "/path/to/project-a",
      "enabled": true,
      "created_at": "2026-04-21T00:00:00Z"
    }
  ]
}
```

The registry should live outside project folders so a single local process can
discover all enabled projects. Project-owned data should remain inside each
project's `.agent-wiki/` folder.

## Implementation Order

1. Add registry read/write helpers in Rust.
2. Add `workspace add/remove/list` CLI commands.
3. Add `supervisor run` that starts one watch loop per enabled project.
4. Add `supervisor status --json` for agent and UI inspection.
5. Add launch instructions for macOS `launchd` and a simple shell fallback.

## Non-Goals For The First Supervisor Slice

- Do not merge multiple projects into one shared wiki.
- Do not require Codex or Claude Code to stay open for sync.
- Do not reimplement sync logic in the TypeScript MCP adapter.
- Do not watch arbitrary source folders until the project config format defines
  that contract explicitly.
