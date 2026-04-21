# agent-wiki

Agents should not rebuild context from scratch every time.

Agent Wiki turns real work experience into a local source of truth, so agents
can answer from decisions, lessons, fixes, and context instead of relying only
on vector match, truncated context, or stale chat memory.

![RAG vs Agent Wiki](docs/assets/rag-vs-agent-wiki.png)

- Local-first: knowledge stays as inspectable files on disk
- AI-native: MCP for agents, CLI for humans and automation
- Built for accuracy: preserve decisions, not just retrieve chunks
- Built for speed: reduce repeated retrieval and context reconstruction
- Evaluation-first: compare against prompt-only, RAG, wiki reference, and hybrid
  approaches

## What Agent Wiki Is

`agent-wiki` gives agents a durable local knowledge workspace instead of a
one-off prompt context. It keeps a markdown wiki on disk, tracks source files,
creates ingest jobs, and exposes a stable local interface that agents and humans
can both operate.

An agent wiki is not just chat memory, a static notes folder, or developer-only
documentation. It is a project-level source of truth for decisions, lessons,
source material, tradeoffs, and domain context that future agents can inspect.

Example uses:

- research notes, source summaries, findings, and open questions
- marketing positioning, customer language, and campaign decisions
- product rationale, roadmap tradeoffs, and specs
- operations runbooks, incident notes, and recurring procedures
- software architecture notes, debugging lessons, and codebase constraints

## Quickstart

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
printf '# Hello\n' > /tmp/agent-wiki-demo/.agent-wiki/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- sync status /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- sync checkpoint /tmp/agent-wiki-demo --json
```

`workspace init` creates:

- `AGENTS.md`
- `CLAUDE.md`
- `.agent-wiki/sources/inbox`
- `.agent-wiki/sources/processed`
- `.agent-wiki/wiki`
- `.agent-wiki/reviews`
- `.agent-wiki/state`
- `.agent-wiki/config`

## How It Works

The current workflow is an active sync loop:

1. Initialize a project workspace under `.agent-wiki/`.
2. Add source material to `.agent-wiki/sources/inbox`.
3. Run `sources scan` to fingerprint source files and create ingest jobs.
4. Run `jobs next` to inspect the next pending job.
5. Run `sync status` before ending substantial work.
6. If sync is needed, consolidate durable facts into `.agent-wiki/wiki`.
7. Run `sync checkpoint` after consolidation so the next status check compares
   against the new source-of-truth state.

In this phase, seamless sync means an explicit, callable workflow that a user,
agent, script, or future supervisor can invoke. Full semantic capture and
automatic wiki writing are future work.

## Why MCP Plus CLI

Agent Wiki uses a Rust-first local runtime with a canonical CLI. The CLI is the
contract for humans, scripts, tests, and agent adapters. The MCP adapter should
stay thin: it wraps the same CLI behavior as structured tools instead of
duplicating workspace or sync logic.

This makes Agent Wiki an AI-native knowledge workspace without giving up local
control:

- humans can run the same commands directly
- agents can use MCP or small client-specific skills
- automation can script setup, source scans, jobs, and sync checks
- workspace state remains inspectable local files

See [docs/universal-agent-wiki-skill.md](docs/universal-agent-wiki-skill.md)
for the client-neutral skill contract.

## Evaluation And RAG Comparison

Agent Wiki is designed to be evaluated against prompt-only context, RAG over raw
source documents, wiki reference workflows, and hybrid approaches.

The evaluation plan tracks:

- accuracy score
- required-fact recall
- stale-answer rate
- hallucinated-detail rate
- source correctness
- first-answer and repeated-answer latency
- context size

Benchmark results are not published yet. The benchmark section should stay empty
until reviewed evaluation runs exist. See [docs/evaluation.md](docs/evaluation.md).

## Current Implemented Slice

- `crates/workspace-format`
  - workspace initialization
  - hidden `.agent-wiki` path layout
  - root `AGENTS.md` and `CLAUDE.md` collaboration reminders
- `crates/core`
  - protocol types
  - SQLite state bootstrap
  - source scanning
  - job retrieval
  - sync status and checkpoint snapshots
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
  - command builders for the current CLI surface
  - protocol-envelope parsing

## Current Limits

This is still a first vertical slice, not a finished end-user product.

What exists now:

- local workspace bootstrap
- CLI-based source scan/job flow
- read-only sync status
- explicit sync checkpoint creation
- daemon refresh loop
- Rust-owned patch authorization boundary
- MCP adapter helpers for the implemented CLI commands
- an agent-agnostic runtime contract that agent-specific skills and adapters can
  wrap
- evaluation schemas and a fixture validator for future benchmark runs

What is not finished:

- full semantic sync capture/consolidation
- automatic wiki writing
- broad `wiki` CLI command surface
- full adapter/runtime parity for future operations
- packaged universal skill installs for non-Codex/non-Claude clients
- reviewed benchmark results
- polished contributor/deployment workflow

## Development

```bash
cargo test
pnpm install
pnpm --filter @agent-wiki/mcp-adapter build
pnpm validate:evaluation
```

## Documentation

- [Architecture](docs/architecture.md)
- [Universal agent skill contract](docs/universal-agent-wiki-skill.md)
- [Evaluation plan](docs/evaluation.md)
- [Supervisor direction](docs/supervisor.md)
- [Original design spec](docs/superpowers/specs/2026-04-18-agent-wiki-design.md)
