# agent-wiki

`agent-wiki` is a local-first wiki runtime for agents.

The project is inspired by:

- Andrej Karpathy's "llm-wiki" idea: keep the knowledge base as plain markdown,
  let the agent maintain it, and make the structure explicit.
- GUI-first projects such as `llm_wiki`: make the wiki easier to browse,
  search, and maintain.

The main difference is the runtime model:

- `agent-wiki` is built around an agent-agnostic local runtime. Codex, Claude
  Code, and other agent clients should use thin skills, adapters, or MCP tools
  over the same CLI contract.
- the source of truth stays on disk as normal files
- the core runtime is local Rust, not an app that requires separate API-key
  setup
- the CLI is the canonical surface, and the MCP adapter is a thin wrapper over
  that CLI

## What It Is

`agent-wiki` keeps a markdown wiki on disk, tracks source files, creates ingest
jobs, and exposes a stable local interface so an agent can:

- initialize a workspace
- scan new source files
- inspect pending jobs
- validate wiki patch requests against a Rust-owned boundary

The goal is to give agents a durable local knowledge workspace instead of a
one-off prompt context.

## How To Use

### 1. Initialize a workspace

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
```

This creates a local workspace with:

- `AGENTS.md`
- `CLAUDE.md`
- `.agent-wiki/sources/inbox`
- `.agent-wiki/sources/processed`
- `.agent-wiki/wiki`
- `.agent-wiki/reviews`
- `.agent-wiki/state`
- `.agent-wiki/config`

The root `AGENTS.md` and `CLAUDE.md` files contain the collaboration reminder:
before ending substantial work, the user or agent should actively invoke
`agent-wiki sync status` and consolidate durable session facts into
`.agent-wiki/wiki` when sync is required.

### 2. Add source material

```bash
printf '# Hello\n' > /tmp/agent-wiki-demo/.agent-wiki/sources/inbox/hello.md
```

### 3. Scan sources and enqueue work

```bash
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
```

This scans the inbox, fingerprints sources, and creates ingest jobs in the
local SQLite state.

### 4. Inspect the next pending job

```bash
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
```

### 5. Check whether the wiki needs sync

```bash
cargo run -p agent-wiki-cli -- sync status /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- sync checkpoint /tmp/agent-wiki-demo --json
```

This read-only command compares project files with
`.agent-wiki/state/sync-checkpoint.json` and reports whether the user or agent
should inspect project changes and update durable wiki notes. In this phase,
"seamless sync" means an explicit, callable checkpoint workflow that fits agent
sessions and local automation. After the wiki has been consolidated,
`sync checkpoint` records the new file snapshot. Full semantic
capture/consolidation is still future work.

### 6. Run the daemon refresh loop

One-shot refresh:

```bash
cd /tmp/agent-wiki-demo
cargo run -p agent-wiki-daemon -- --once
```

The repo also contains a live watch-loop path that refreshes after source
changes.

## Current Implemented Slice

- `crates/workspace-format`
  - workspace initialization
  - path layout
- `crates/core`
  - protocol types
  - SQLite state bootstrap
  - source scanning
  - job retrieval
  - sync checkpoint status
  - wiki patch validation boundary
- `crates/cli`
  - `workspace init`
  - `workspace status`
  - `sources scan`
  - `jobs next`
  - `sync status`
  - `sync checkpoint`
- `crates/daemon`
  - `--once` refresh
  - watch-loop refresh behavior
- `packages/mcp-adapter`
  - thin command builders for the currently supported CLI surface, including
    sync status and checkpoint

## Current Limits

This is still a first vertical slice, not a finished end-user product.

What exists now:

- local workspace bootstrap
- CLI-based source scan/job flow
- read-only sync checkpoint status
- explicit sync checkpoint creation
- daemon refresh loop
- Rust-owned patch authorization boundary
- MCP adapter helpers for the implemented CLI commands
- an agent-agnostic runtime contract that agent-specific skills and adapters
  can wrap

What is not finished:

- full semantic sync capture/consolidation
- universal skill packaging for non-Codex/non-Claude agent clients
- full `wiki` CLI command surface
- multi-project supervisor commands
- full adapter/runtime parity for every planned operation
- polished contributor/deployment workflow

## Development

### Quickstart

```bash
cargo test
pnpm install
pnpm --filter @agent-wiki/mcp-adapter build
```

### Smoke check

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
printf '# Hello\n' > /tmp/agent-wiki-demo/.agent-wiki/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- sync status /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- sync checkpoint /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```

This smoke flow validates the currently implemented Rust CLI runtime and then
runs the adapter package tests.

The adapter test is narrower than full end-to-end runtime parity: it validates
command construction and protocol-envelope parsing for the currently supported
CLI surface.

## Architecture

See:

- [docs/architecture.md](docs/architecture.md)
- [docs/evaluation.md](docs/evaluation.md)
- [docs/supervisor.md](docs/supervisor.md)
- [docs/universal-agent-wiki-skill.md](docs/universal-agent-wiki-skill.md)
- [docs/superpowers/specs/2026-04-18-agent-wiki-design.md](docs/superpowers/specs/2026-04-18-agent-wiki-design.md)
