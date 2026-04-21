# Architecture

`agent-wiki` is a Rust-first local runtime with a canonical CLI and thin
agent-facing adapters such as the TypeScript MCP adapter.

The core product contract is agent-agnostic: project knowledge stays in local
files, Rust owns the workspace and state rules, and each agent client should
connect through a small skill, adapter, or CLI wrapper instead of getting its
own runtime.

See [universal-agent-wiki-skill.md](universal-agent-wiki-skill.md) for the
client-neutral workflow that agent-specific skills should implement.

## Data Flow

1. Workspace files live on disk under a standard `.agent-wiki` directory
   layout.
2. `crates/workspace-format` defines the paths and initialization rules.
3. `crates/core` owns SQLite state, source scanning, job creation, and the
   protocol types.
4. `crates/cli` exposes the user-facing JSON command surface.
5. `packages/mcp-adapter` adapts the Rust CLI protocol into structured MCP
   tools without duplicating business logic.
6. Agent-specific skills, such as Codex or Claude Code instructions, should
   remain thin wrappers over the same CLI/MCP contract.

## Current Runtime Boundary

- Workspace initialization creates the on-disk structure and default config
  files.
- Source scanning reads `sources/inbox`, fingerprints files, and queues
  ingest jobs into `state/jobs.db`.
- `jobs next` reads the next pending job from SQLite.
- `sync status` is an explicit, read-only checkpoint check. A user or agent
  invokes it before ending substantial work to decide whether durable wiki
  consolidation is needed.
- `sync checkpoint` writes the current project snapshot after consolidation so
  future status checks compare against the new source-of-truth state.
- The CLI is the canonical entry point for humans and automation.
- The MCP adapter should stay thin and defer all real workspace logic to Rust.
- Multi-project watching should be handled by a future local supervisor. See
  [supervisor.md](supervisor.md).

## Workspace State

The current workspace layout is:

```text
.agent-wiki/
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
    sync-checkpoint.json
  config/
    workspace.yaml
    AGENTS.md
    CLAUDE.md
```

The runtime stores rebuildable metadata in `.agent-wiki/state/` and keeps
user-facing content in `.agent-wiki/sources/` and `.agent-wiki/wiki/`.

## Sync Model

The current sync model is active, not automatic. `sync status` detects whether
the project has changed since the last checkpoint and returns instructions for
the user or agent to consolidate durable facts into `.agent-wiki/wiki`.

This supports the SEO-facing "seamless sync" direction as a callable workflow:
the check and checkpoint steps are explicit, scriptable, and usable by agents.
The later product step is to add semantic capture commands that can propose or
apply reviewed wiki consolidation.
