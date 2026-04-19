# Contributing

`agent-wiki` is in the first vertical-slice implementation stage.

## Current Workflow

1. Make changes in the narrowest owned surface possible.
2. Keep the CLI as the canonical source of command truth.
3. Keep the TypeScript adapter thin and delegate business logic to Rust.
4. Update the architecture and quickstart docs when command or workflow
   behavior changes.

## Local Verification

Run the Rust workspace tests first:

```bash
cargo test
```

Then verify the adapter package when its surface changes:

```bash
pnpm install
pnpm --filter @agent-wiki/mcp-adapter build
pnpm --filter @agent-wiki/mcp-adapter test
```

## Smoke Flow

The current end-to-end smoke flow is:

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
touch /tmp/agent-wiki-demo/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```

If the Task 7 adapter mapping is still pending, keep the smoke wording
conservative and avoid inventing tool names or commands that are not yet
implemented.
