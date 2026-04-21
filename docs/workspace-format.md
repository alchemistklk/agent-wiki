# Workspace Format

`agent-wiki` workspaces are plain directories on disk. When a user initializes
a project folder, the runtime creates the standard layout under a hidden
`.agent-wiki` directory and expects contributors to keep the structure stable.

Required paths under `.agent-wiki`:

- `sources/inbox`
- `sources/processed`
- `wiki`
- `reviews/open`
- `reviews/resolved`
- `state`
- `config`

Default files created during initialization:

- `AGENTS.md`
- `CLAUDE.md`
- `wiki/index.md`
- `wiki/log.md`
- `config/workspace.yaml`
- `config/AGENTS.md`
- `config/CLAUDE.md`

The root-level `AGENTS.md` and `CLAUDE.md` files are examples of
agent-specific instruction files. They remind compatible agent clients to run
`agent-wiki sync status <project> --json` before ending substantial tasks. The
command checks `.agent-wiki/state/sync-checkpoint.json` and reports whether the
user or agent should inspect project changes since the previous checkpoint and
consolidate durable session facts into `.agent-wiki/wiki`.

`sync status` is read-only. It does not create or update checkpoints. In this
runtime slice, sync is an active checkpoint workflow invoked by a user, script,
or agent. After consolidation, `agent-wiki sync checkpoint <project> --json`
records the new snapshot; full semantic wiki consolidation remains future work.

The workspace initializer also creates the `wiki/topics`, `wiki/entities`, and
`wiki/sources` subdirectories so future tasks can place generated content in a
predictable location.
