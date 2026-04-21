# SEO-Aligned Agent Wiki Next Phase Implementation Plan

## Goal

Turn the current SEO/product direction into an implementation sequence that is
honest about the runtime's current state and moves `agent-wiki` toward:

- an agent-agnostic core runtime
- explicit user/agent-invoked sync
- MCP/CLI parity for the supported surface
- a measurable evaluation pipeline before public benchmark claims

This plan assumes the current `sync status` foundation remains in scope and
does not implement full automatic semantic consolidation in one jump.

## Current Worktree Cleanup

The current dirty tree contains real implementation work rather than obvious
generated noise:

- `.agent-wiki` workspace layout migration and docs/tests updates
- `sync status` Rust CLI/core implementation
- MCP adapter `sync status` command mapping
- SEO-aligned docs for broad agent positioning and active sync
- evaluation plan docs

Do not revert these files as cleanup. The practical cleanup path is to split
the current work into reviewable commits:

1. workspace layout and instruction files
2. `sync status` core/CLI
3. MCP adapter parity for `sync status`
4. product docs and evaluation plan

Before committing, run the verification commands listed at the end of this
plan and inspect `git diff --stat` for unrelated churn.

## Phase 1: Normalize Agent-Agnostic Positioning

Purpose:

Make the product architecture match the SEO requirement: `agent-wiki` is for
agents broadly, while Codex and Claude are concrete client examples.

Tasks:

- Update durable docs to avoid defining the product as "for coding agents" only.
- Keep Codex/Claude references as examples of compatible clients.
- Define "universal skill" as a thin instruction/wrapper contract over the
  canonical CLI/MCP surface, not as a separate runtime.
- Add a docs section that explains the adapter model:
  - Rust core owns state and workspace rules.
  - CLI is canonical.
  - MCP exposes structured agent tools.
  - Codex/Claude/other clients use small skills or wrappers.

Acceptance criteria:

- README and architecture docs describe an agent-agnostic runtime.
- Existing Codex/Claude instruction files are described as examples.
- No public docs imply the runtime is limited to software/coding work.

## Phase 2: Active Sync Lifecycle

Purpose:

Make "seamless sync" mean an explicit, reliable workflow invoked by a user,
agent, script, or future supervisor.

Current implemented foundation:

- `agent-wiki sync status <project> --json`
- `.agent-wiki/state/sync-checkpoint.json`
- read-only change detection

Next implementation tasks:

- Add `agent-wiki sync checkpoint <project> --json`.
- Write the current project file snapshot to
  `.agent-wiki/state/sync-checkpoint.json`.
- Keep checkpoint creation explicit; do not make `sync status` mutate state.
- Add `synced_at`, file length, modified time, and versioned schema.
- Return a JSON envelope with checkpoint path, tracked file count, and ignored
  directory summary.
- Update generated agent instructions to say:
  - run `sync status`
  - consolidate durable facts into `.agent-wiki/wiki` if needed
  - run `sync checkpoint` after consolidation

Acceptance criteria:

- `sync status` remains read-only.
- `sync checkpoint` creates or refreshes the checkpoint.
- Passing either `/project` or `/project/.agent-wiki` resolves consistently.
- Ignored directories stay excluded:
  - `.git`
  - `.agent-wiki/state`
  - `target`
  - `node_modules`
  - `dist`

## Phase 3: MCP/CLI Supported-Surface Parity

Purpose:

Ensure the AI-native positioning is backed by the adapter for every currently
supported CLI command.

Current supported CLI surface:

- `workspace status`
- `sources scan`
- `jobs next`
- `sync status`

Tasks:

- Keep `buildSyncStatusCommand()` exported from the MCP adapter.
- Add future `buildSyncCheckpointCommand()` when Phase 2 lands.
- Add schema coverage only where the adapter needs structured request
  validation; avoid moving business logic into TypeScript.
- Update adapter docs/examples to list the supported command builders.

Acceptance criteria:

- `pnpm --filter @agent-wiki/mcp-adapter test` covers each supported builder.
- The adapter remains a command builder/protocol parser, not a second runtime.

## Phase 4: Universal Skill Contract

Purpose:

Package the broad-agent story as a reusable instruction contract.

Tasks:

- Define a `universal-agent-wiki-skill.md` or equivalent template in docs.
- The template should be portable across agent clients and include:
  - required command path
  - workspace argument rule
  - active sync workflow
  - limits and non-goals
  - expected JSON command examples
- Keep Codex-specific install paths out of the universal contract.
- Keep the local Codex skill as one concrete implementation of the universal
  contract.

Acceptance criteria:

- Universal skill docs are client-neutral.
- Codex/Claude examples are adapters over the universal workflow.
- The workflow can be copied into another agent environment without changing
  runtime code.

## Phase 5: Evaluation Harness Design

Purpose:

Move from an evaluation plan to runnable evidence before SEO benchmark claims.

Tasks:

- Create `evaluations/` with:
  - `runs/`
  - `fixtures/`
  - `schemas/`
- Define JSONL schemas for:
  - corpus records
  - questions
  - answers
  - scores
  - summary metrics
- Add a small validation script or Rust/Node command that checks run folders for
  required files and required fields.
- Create a first tiny fixture run with placeholder-safe data that proves the
  schema, not benchmark performance.
- Keep real benchmark numbers unpublished until a real run is reviewed.

Acceptance criteria:

- A run folder can be validated locally.
- The summary output includes:
  - average accuracy score
  - required-fact recall
  - stale-answer rate
  - hallucinated-detail rate
  - source correctness
  - first-answer latency
  - repeated-answer latency
  - context size
- Docs clearly distinguish "evaluation harness exists" from "benchmark results
  prove product superiority."

## Phase 6: SEO Copy Guardrails

Purpose:

Make sure future page copy does not outrun implementation.

Allowed before benchmark execution:

- "Agent Wiki is designed for measurable evaluation."
- "The current runtime provides the local source-of-truth foundation."
- "Sync is an explicit checkpoint workflow agents can invoke."

Not allowed before benchmark execution:

- unmeasured comparative speed claims against RAG
- unmeasured comparative answer-quality claims against RAG
- claims that sync happens fully automatically without explicit invocation

Acceptance criteria:

- Homepage and comparison copy include current limits.
- Benchmark sections stay empty until the evaluation harness has real reviewed
  results.
- Any speed/accuracy claim links to a run folder and scoring rubric.

## Verification

Run after each implementation slice:

```bash
cargo fmt
cargo test
pnpm --filter @agent-wiki/mcp-adapter test
```

Run before publishing docs or SEO pages:

```bash
rg -n "comparative speed|comparative answer-quality|fully automatically" README.md docs
```

Expected result: no unsupported benchmark or automatic-sync claims.
