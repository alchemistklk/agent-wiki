# agent-wiki Design

## Goal

Build `agent-wiki` as an open-source, local-first wiki runtime for coding
agents. The system should keep a markdown wiki on disk, expose a safe local
runtime for indexing and job orchestration, and let Codex or Claude Code use
the wiki without requiring a separate API-key setup inside `agent-wiki`.

## Product Scope

- Single-user, local-first v1
- Plain files on disk as the visible source of truth
- Local daemon for state, indexing, jobs, and file watching
- Rust core plus a thin TypeScript MCP adapter
- CLI as the canonical interface
- MCP as the agent-native wrapper over the CLI/runtime

## Non-Goals For V1

- Multi-user collaboration
- Built-in hosted model access
- Vector search as a requirement
- Arbitrary file-write APIs
- Desktop GUI as part of the initial implementation

## Core Architecture

The system has three functional layers:

1. Rust core
   - Owns workspace rules, scanning, source tracking, indexing, job queue,
     review state, patch validation, and safe writes.
2. Canonical CLI
   - Exposes stable commands for humans, automation, and the MCP adapter.
3. TypeScript MCP adapter
   - Wraps the Rust interface as structured agent tools without duplicating
     business logic.

The daemon owns state and orchestration. The agent owns reasoning and proposes
wiki patches. Rust validates every patch before persistence.

## Workspace Contract

```text
my-agent-wiki/
  sources/
    inbox/
    processed/
  wiki/
    index.md
    log.md
    overview.md
    topics/
    entities/
    sources/
  reviews/
    open/
    resolved/
  state/
    jobs.db
    fingerprints.json
    graph.json
    search.db
    daemon.log
  config/
    workspace.yaml
    AGENTS.md
    CLAUDE.md
```

Rules:

- `sources/` contains raw or imported materials
- `wiki/` contains agent-maintained markdown
- `reviews/` contains human decision points
- `state/` contains daemon-owned rebuildable metadata
- `config/AGENTS.md` and `config/CLAUDE.md` adapt the same wiki rules to each
  agent environment

Each wiki page should use frontmatter with:

- `id`
- `type`
- `title`
- `sources`
- `updated_at`

## Execution Model

The daemon detects changes, creates jobs, and coordinates deterministic work.
When reasoning is required, the agent consumes structured context, proposes a
constrained patch, and the Rust core validates that patch against workspace
rules before applying it.

Primary v1 workflows:

1. Ingest new sources
2. Nightly lint and repair pass
3. Review digest generation

`query` is useful but secondary to maintenance in v1.

## Tech Stack

### Rust

- `tokio`
- `clap`
- `serde`, `serde_json`, `serde_yaml`
- `anyhow`, `thiserror`
- `notify`
- `rusqlite`
- `pulldown-cmark`

Suggested crates:

- `crates/core`
- `crates/daemon`
- `crates/cli`
- `crates/workspace-format`

### TypeScript

- `Node.js 22+`
- `pnpm`
- `zod`
- `packages/mcp-adapter`

TypeScript should only adapt the Rust runtime to MCP. It should not contain
wiki business logic.

## Protocol Layer

The system uses a versioned JSON protocol independent of transport.

### Request Envelope

```json
{
  "version": "v1",
  "request_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "command": "jobs.next",
  "workspace": "/absolute/path/to/workspace",
  "payload": {}
}
```

### Response Envelope

```json
{
  "version": "v1",
  "request_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "ok": true,
  "data": {},
  "error": null
}
```

### Error Envelope

```json
{
  "code": "JOB_NOT_FOUND",
  "message": "No pending job exists",
  "details": {}
}
```

### Command Families

- `workspace.*`
- `sources.*`
- `jobs.*`
- `wiki.*`
- `reviews.*`
- `lint.*`

### Patch Contract

Agents submit constrained patch requests rather than raw writes. Rust validates:

- path authorization
- operation type
- expected file hash
- frontmatter validity
- structural invariants

This keeps the persistence boundary inside Rust.

## CLI And Transport

The long-term protocol model is dual:

- CLI JSON for one-shot commands
- local daemon RPC for stateful or streaming operations

The schema stays the same across both transports.

For v1:

- start with CLI JSON first
- define messages so daemon RPC can adopt them later

## Open-Source Shape

Repository layout:

```text
agent-wiki/
  crates/
    core/
    daemon/
    cli/
    workspace-format/
  packages/
    mcp-adapter/
  docs/
  examples/
```

Initial public-facing files:

- `README.md`
- `LICENSE`
- `CONTRIBUTING.md`
- `docs/architecture.md`
- `docs/workspace-format.md`
- `docs/protocol.md`
- `examples/basic-workspace/`

## Implementation Priorities

1. Rust workspace and CLI skeleton
2. Workspace format and SQLite state model
3. Daemon with file watching and job queue
4. Deterministic commands: scan, ingest-plan, lint, review-list
5. TypeScript MCP adapter over the Rust interface
6. First end-to-end agent patch workflow

## Acceptance Criteria For V1

- A local workspace can be initialized and scanned
- New sources can produce structured ingest jobs
- The CLI can inspect jobs and reviews in JSON form
- The agent can read curated context and submit a constrained patch
- Rust validates and applies accepted patches safely
- The wiki remains plain markdown on disk throughout
