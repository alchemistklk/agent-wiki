# Architecture

`agent-wiki` is a Rust-first local runtime with a canonical CLI and a thin
TypeScript MCP adapter.

## Data Flow

1. Workspace files live on disk under a standard `agent-wiki` directory
   layout.
2. `crates/workspace-format` defines the paths and initialization rules.
3. `crates/core` owns SQLite state, source scanning, job creation, and the
   protocol types.
4. `crates/cli` exposes the user-facing JSON command surface.
5. `packages/mcp-adapter` adapts the Rust CLI protocol into structured agent
   tools without duplicating business logic.

## Current Runtime Boundary

- Workspace initialization creates the on-disk structure and default config
  files.
- Source scanning reads `sources/inbox`, fingerprints files, and queues
  ingest jobs into `state/jobs.db`.
- `jobs next` reads the next pending job from SQLite.
- The CLI is the canonical entry point for humans and automation.
- The MCP adapter should stay thin and defer all real workspace logic to Rust.

## Workspace State

The current workspace layout is:

```text
sources/
  inbox/
  processed/
wiki/
  index.md
  log.md
  topics/
  entities/
  sources/
reviews/
  open/
  resolved/
state/
  jobs.db
config/
  workspace.yaml
  AGENTS.md
  CLAUDE.md
```

The runtime stores rebuildable metadata in `state/` and keeps user-facing
content in `sources/` and `wiki/`.
