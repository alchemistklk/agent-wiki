# Universal Agent Wiki Skill Contract

This document defines the portable Agent Wiki workflow that any agent client can
adopt. It is intentionally client-neutral: Codex, Claude Code, MCP clients, and
other local agents should wrap this contract rather than inventing separate
runtime behavior.

## Runtime Contract

The canonical runtime surface is the `agent-wiki` CLI. Agent-specific skills and
adapters should call the same commands a human can run locally.

Required commands:

```bash
agent-wiki workspace status <project> --json
agent-wiki sources scan <project> --json
agent-wiki jobs next <project> --json
agent-wiki sync status <project> --json
agent-wiki sync checkpoint <project> --json
```

The `<project>` argument is always the project folder. Passing
`<project>/.agent-wiki` is also accepted by the runtime, but skill instructions
should prefer the project folder because it is easier for users to recognize.

## Active Sync Workflow

Before ending substantial work:

1. Run `agent-wiki sync status <project> --json`.
2. If `needs_sync` is `false`, no wiki update is required.
3. If `needs_sync` is `true`, inspect the changed project files and consolidate
   durable facts into `.agent-wiki/wiki`.
4. Run `agent-wiki sync checkpoint <project> --json` after consolidation so the
   next status check compares against the new source-of-truth state.

Durable facts include:

- decisions
- implemented changes
- architecture notes
- domain vocabulary
- repeated explanations
- open questions
- next steps

Do not only summarize the chat. The wiki should capture reusable project truth
that future agents can inspect.

## Source Ingest Workflow

When new source material is placed in `.agent-wiki/sources/inbox`:

1. Run `agent-wiki sources scan <project> --json`.
2. Run `agent-wiki jobs next <project> --json`.
3. Use pending jobs to decide what source material needs agent review or wiki
   consolidation.

## Adapter Rules

Adapters and skills must stay thin:

- Do call the CLI or MCP tools.
- Do pass explicit project paths.
- Do preserve JSON envelopes for machine-readable behavior.
- Do show current limits when a command does not exist.
- Do not duplicate Rust workspace, scan, or sync logic in another language.
- Do not claim automatic semantic consolidation unless a reviewed command
  performs it.

## Current Limits

This contract covers the current active sync and source/job workflow. Full
semantic capture, automatic wiki writing, and broad `wiki` CLI operations are
future runtime work.

Agent clients can still use the workflow today because every required action is
explicit, local, inspectable, and scriptable.
