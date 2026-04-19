# agent-wiki

`agent-wiki` is a local-first wiki runtime for coding agents.

It keeps a markdown wiki on disk, lets a local daemon manage indexing and jobs,
and exposes a stable CLI plus a thin MCP adapter so tools like Codex and Claude
Code can work against the same workspace safely.

## Goals

- Plain files on disk as the user-visible source of truth
- Rust core for durability, safety, and local performance
- CLI as the canonical public interface
- MCP as an agent-friendly wrapper over the CLI
- No separate end-user API-key setup for the core product model

## Architecture

- [docs/architecture.md](docs/architecture.md) describes the current runtime
  shape and data flow.
- Current implemented slice:
  - `crates/workspace-format`: workspace initialization and path conventions
  - `crates/core`: protocol types, SQLite state, source scanning, and job
    retrieval
  - `crates/cli`: JSON commands for `workspace init/status`, `sources scan`,
    and `jobs next`
- Present in the repo but not yet feature-complete:
  - `crates/daemon`: crate and tests for refresh/watch behavior, but not a full
    end-user daemon workflow
  - `packages/mcp-adapter`: command-building and protocol-parsing helpers; not
    full CLI/runtime parity across the planned adapter surface

## Status

This repository is in the first vertical-slice implementation stage.

See [docs/superpowers/specs/2026-04-18-agent-wiki-design.md](docs/superpowers/specs/2026-04-18-agent-wiki-design.md) for the current design.

## Contributor Quickstart

```bash
cargo test
pnpm install
pnpm --filter @agent-wiki/mcp-adapter build
```

## Current Smoke Check

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
touch /tmp/agent-wiki-demo/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```

This checks the currently implemented Rust CLI flow and then runs the adapter
package test suite.

The adapter test is narrower than full end-to-end parity: it verifies command
construction and protocol-envelope parsing, not that every planned adapter
command is implemented by the current Rust CLI.
