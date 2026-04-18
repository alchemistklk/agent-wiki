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

## Planned Architecture

- `crates/core`: workspace rules, job model, patch validation, indexing logic
- `crates/daemon`: background queue runner and file watching
- `crates/cli`: canonical command surface
- `crates/workspace-format`: page/frontmatter/path conventions
- `packages/mcp-adapter`: thin TypeScript wrapper over the Rust interface

## Status

This repository is in the design and planning stage.

See [docs/superpowers/specs/2026-04-18-agent-wiki-design.md](docs/superpowers/specs/2026-04-18-agent-wiki-design.md) for the current design.

## Development Bootstrap

```bash
cargo test
pnpm install
pnpm build:mcp
```
