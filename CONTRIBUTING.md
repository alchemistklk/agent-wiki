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

Today that adapter test covers command construction and protocol-response
parsing for the adapter package. It does not prove full runtime support for
every planned adapter command.

## Smoke Flow

The current smoke flow for the implemented runtime slice is:

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
touch /tmp/agent-wiki-demo/.agent-wiki/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- sources scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```

Treat the first three commands as the actual runtime smoke test. Treat the
adapter test as a separate package-level check for wrapper behavior, not as
proof of adapter-to-runtime parity across the broader planned command set.
