# Workspace Format

`agent-wiki` workspaces are plain directories on disk. The runtime creates the
standard layout during initialization and expects contributors to keep the
structure stable.

Required top-level paths:

- `sources/inbox`
- `sources/processed`
- `wiki`
- `reviews/open`
- `reviews/resolved`
- `state`
- `config`

Default files created during initialization:

- `wiki/index.md`
- `wiki/log.md`
- `config/workspace.yaml`
- `config/AGENTS.md`
- `config/CLAUDE.md`

The workspace initializer also creates the `wiki/topics`, `wiki/entities`, and
`wiki/sources` subdirectories so future tasks can place generated content in a
predictable location.
