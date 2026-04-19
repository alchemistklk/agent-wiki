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
- `crates/core`: workspace rules, job model, patch validation, indexing logic
- `crates/daemon`: background queue runner and file watching
- `crates/cli`: canonical command surface
- `crates/workspace-format`: page/frontmatter/path conventions
- `packages/mcp-adapter`: thin TypeScript wrapper over the Rust interface

## Status

This repository is in the first vertical-slice implementation stage.

See [docs/superpowers/specs/2026-04-18-agent-wiki-design.md](docs/superpowers/specs/2026-04-18-agent-wiki-design.md) for the current design.

## Contributor Quickstart

```bash
cargo test
pnpm install
pnpm --filter @agent-wiki/mcp-adapter build
```

## First End-to-End Smoke Test

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
touch /tmp/agent-wiki-demo/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```

The current adapter package is still a thin bootstrap layer, so keep the smoke
flow conservative if the Task 7 mapping has not landed yet.
