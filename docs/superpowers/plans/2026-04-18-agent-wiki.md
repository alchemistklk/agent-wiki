# agent-wiki Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the first end-to-end `agent-wiki` vertical slice: initialize a workspace, scan sources, create jobs, inspect them through a JSON CLI, and expose the same flow through a thin TypeScript MCP adapter.

**Architecture:** `agent-wiki` is a Rust-first local runtime. Rust owns workspace rules, SQLite state, job orchestration, protocol validation, and safe patch application. The CLI is the canonical public surface, and the TypeScript MCP package only adapts the Rust JSON protocol into structured agent tools.

**Tech Stack:** Rust (`tokio`, `clap`, `serde`, `serde_json`, `serde_yaml`, `notify`, `rusqlite`, `thiserror`, `anyhow`), Node.js 22+, TypeScript, `pnpm`, `zod`, SQLite, Cargo workspace.

---

## File Structure

This plan creates the initial repo layout below. Keep these responsibilities stable during implementation.

- `Cargo.toml`: cargo workspace root and shared dependency versions
- `rustfmt.toml`: Rust formatting defaults
- `crates/workspace-format/src/lib.rs`: workspace paths, page metadata, and initialization helpers
- `crates/core/src/lib.rs`: protocol envelope, database layer, source scanning, job creation
- `crates/core/src/db.rs`: SQLite schema and query helpers
- `crates/core/src/protocol.rs`: request/response/error types
- `crates/core/src/jobs.rs`: job creation, listing, and completion logic
- `crates/core/src/sources.rs`: source file scanning and fingerprinting
- `crates/cli/src/main.rs`: user-facing `agent-wiki` command surface
- `crates/daemon/src/main.rs`: file watching and queue refresh loop
- `packages/mcp-adapter/package.json`: Node package metadata
- `packages/mcp-adapter/src/index.ts`: MCP tool wrapper over the Rust CLI JSON interface
- `packages/mcp-adapter/src/schema.ts`: `zod` request/response validation
- `examples/basic-workspace/`: fixture workspace used in tests and docs
- `docs/architecture.md`: implementation-oriented architecture summary
- `docs/protocol.md`: stable v1 protocol reference
- `docs/workspace-format.md`: workspace layout and frontmatter rules

### Task 1: Bootstrap the Rust and TypeScript Workspace

**Files:**
- Create: `Cargo.toml`
- Create: `rustfmt.toml`
- Create: `crates/core/Cargo.toml`
- Create: `crates/core/src/lib.rs`
- Create: `crates/workspace-format/Cargo.toml`
- Create: `crates/workspace-format/src/lib.rs`
- Create: `crates/cli/Cargo.toml`
- Create: `crates/cli/src/main.rs`
- Create: `crates/daemon/Cargo.toml`
- Create: `crates/daemon/src/main.rs`
- Create: `package.json`
- Create: `pnpm-workspace.yaml`
- Create: `packages/mcp-adapter/package.json`
- Create: `packages/mcp-adapter/tsconfig.json`
- Create: `packages/mcp-adapter/src/index.ts`
- Modify: `README.md`

- [ ] **Step 1: Write the failing bootstrap tests**

```rust
// crates/workspace-format/tests/bootstrap.rs
use workspace_format::WorkspacePaths;

#[test]
fn workspace_paths_are_stable() {
    let paths = WorkspacePaths::new("/tmp/agent-wiki");
    assert!(paths.root.ends_with("agent-wiki"));
    assert!(paths.sources_inbox.ends_with("sources/inbox"));
    assert!(paths.wiki_root.ends_with("wiki"));
}
```

```rust
// crates/core/tests/bootstrap.rs
use agent_wiki_core::protocol::ProtocolVersion;

#[test]
fn protocol_defaults_to_v1() {
    assert_eq!(ProtocolVersion::V1.as_str(), "v1");
}
```

- [ ] **Step 2: Run the tests to verify the repo is not bootstrapped yet**

Run: `cargo test`
Expected: FAIL with missing `Cargo.toml` or missing crates.

- [ ] **Step 3: Create the Cargo workspace and crate manifests**

```toml
# Cargo.toml
[workspace]
members = [
  "crates/core",
  "crates/workspace-format",
  "crates/cli",
  "crates/daemon",
]
resolver = "2"

[workspace.package]
edition = "2024"
license = "MIT"
version = "0.1.0"

[workspace.dependencies]
anyhow = "1"
clap = { version = "4.5", features = ["derive"] }
notify = "8"
rusqlite = { version = "0.37", features = ["bundled"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"
sha2 = "0.10"
thiserror = "2"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "signal", "time"] }
```

```toml
# crates/workspace-format/Cargo.toml
[package]
name = "workspace-format"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde.workspace = true
```

```toml
# crates/core/Cargo.toml
[package]
name = "agent-wiki-core"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
anyhow.workspace = true
rusqlite.workspace = true
serde.workspace = true
serde_json.workspace = true
sha2.workspace = true
thiserror.workspace = true
workspace-format = { path = "../workspace-format" }
```

```toml
# crates/cli/Cargo.toml
[package]
name = "agent-wiki-cli"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
agent-wiki-core = { path = "../core" }
anyhow.workspace = true
clap.workspace = true
serde_json.workspace = true
workspace-format = { path = "../workspace-format" }
```

```toml
# crates/daemon/Cargo.toml
[package]
name = "agent-wiki-daemon"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
agent-wiki-core = { path = "../core" }
anyhow.workspace = true
notify.workspace = true
tokio.workspace = true
workspace-format = { path = "../workspace-format" }
```

- [ ] **Step 4: Add the initial crate skeletons**

```rust
// crates/workspace-format/src/lib.rs
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct WorkspacePaths {
    pub root: PathBuf,
    pub sources_inbox: PathBuf,
    pub sources_processed: PathBuf,
    pub wiki_root: PathBuf,
    pub reviews_open: PathBuf,
    pub reviews_resolved: PathBuf,
    pub state_root: PathBuf,
    pub config_root: PathBuf,
}

impl WorkspacePaths {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        Self {
            sources_inbox: root.join("sources/inbox"),
            sources_processed: root.join("sources/processed"),
            wiki_root: root.join("wiki"),
            reviews_open: root.join("reviews/open"),
            reviews_resolved: root.join("reviews/resolved"),
            state_root: root.join("state"),
            config_root: root.join("config"),
            root,
        }
    }
}
```

```rust
// crates/core/src/lib.rs
pub mod protocol;
```

```rust
// crates/core/src/protocol.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolVersion {
    V1,
}

impl ProtocolVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V1 => "v1",
        }
    }
}
```

```rust
// crates/cli/src/main.rs
fn main() {
    println!("agent-wiki CLI bootstrap");
}
```

```rust
// crates/daemon/src/main.rs
fn main() {
    println!("agent-wiki daemon bootstrap");
}
```

- [ ] **Step 5: Add the Node workspace skeleton**

```json
// package.json
{
  "name": "agent-wiki",
  "private": true,
  "packageManager": "pnpm@10.0.0",
  "scripts": {
    "build:mcp": "pnpm --filter @agent-wiki/mcp-adapter build",
    "test:mcp": "pnpm --filter @agent-wiki/mcp-adapter test"
  }
}
```

```yaml
# pnpm-workspace.yaml
packages:
  - "packages/*"
```

```json
// packages/mcp-adapter/package.json
{
  "name": "@agent-wiki/mcp-adapter",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "scripts": {
    "build": "tsc -p tsconfig.json",
    "test": "node --test dist/index.test.js"
  },
  "dependencies": {
    "zod": "^3.24.0"
  },
  "devDependencies": {
    "typescript": "^5.8.0"
  }
}
```

```ts
// packages/mcp-adapter/src/index.ts
export function notImplemented(): string {
  return "agent-wiki MCP adapter bootstrap";
}
```

- [ ] **Step 6: Update the README with the bootstrap commands**

```md
## Development Bootstrap

```bash
cargo test
pnpm install
pnpm build:mcp
```
```

- [ ] **Step 7: Run the tests and builds**

Run: `cargo test`
Expected: PASS with the bootstrap tests green.

Run: `pnpm install && pnpm build:mcp`
Expected: PASS with `packages/mcp-adapter/dist/index.js` generated.

- [ ] **Step 8: Commit the bootstrap**

```bash
git add Cargo.toml rustfmt.toml package.json pnpm-workspace.yaml crates packages README.md
git commit -m "chore: bootstrap rust and typescript workspaces"
```

### Task 2: Define the Workspace Format and Initialization Flow

**Files:**
- Modify: `crates/workspace-format/src/lib.rs`
- Create: `crates/workspace-format/tests/init.rs`
- Create: `docs/workspace-format.md`
- Create: `examples/basic-workspace/.gitkeep`
- Create: `examples/basic-workspace/config/workspace.yaml`

- [ ] **Step 1: Write the failing workspace initialization test**

```rust
// crates/workspace-format/tests/init.rs
use std::fs;
use tempfile::tempdir;
use workspace_format::{initialize_workspace, WorkspacePaths};

#[test]
fn initialize_workspace_creates_required_directories_and_files() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("wiki-space");

    initialize_workspace(&root).unwrap();

    let paths = WorkspacePaths::new(&root);
    assert!(paths.sources_inbox.is_dir());
    assert!(paths.wiki_root.join("index.md").is_file());
    assert!(paths.config_root.join("workspace.yaml").is_file());
    assert!(fs::read_to_string(paths.config_root.join("AGENTS.md")).unwrap().contains("agent-wiki"));
}
```

- [ ] **Step 2: Run the test to verify initialization is missing**

Run: `cargo test -p workspace-format initialize_workspace_creates_required_directories_and_files -- --exact`
Expected: FAIL with unresolved import or missing function.

- [ ] **Step 3: Implement the workspace initializer and default files**

```rust
// crates/workspace-format/src/lib.rs
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct WorkspacePaths {
    pub root: PathBuf,
    pub sources_inbox: PathBuf,
    pub sources_processed: PathBuf,
    pub wiki_root: PathBuf,
    pub reviews_open: PathBuf,
    pub reviews_resolved: PathBuf,
    pub state_root: PathBuf,
    pub config_root: PathBuf,
}

impl WorkspacePaths {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        Self {
            sources_inbox: root.join("sources/inbox"),
            sources_processed: root.join("sources/processed"),
            wiki_root: root.join("wiki"),
            reviews_open: root.join("reviews/open"),
            reviews_resolved: root.join("reviews/resolved"),
            state_root: root.join("state"),
            config_root: root.join("config"),
            root,
        }
    }
}

pub fn initialize_workspace(root: impl AsRef<Path>) -> std::io::Result<()> {
    let paths = WorkspacePaths::new(root);

    for dir in [
        &paths.sources_inbox,
        &paths.sources_processed,
        &paths.wiki_root,
        &paths.wiki_root.join("topics"),
        &paths.wiki_root.join("entities"),
        &paths.wiki_root.join("sources"),
        &paths.reviews_open,
        &paths.reviews_resolved,
        &paths.state_root,
        &paths.config_root,
    ] {
        fs::create_dir_all(dir)?;
    }

    fs::write(paths.wiki_root.join("index.md"), "# Wiki Index\n")?;
    fs::write(paths.wiki_root.join("log.md"), "# Change Log\n")?;
    fs::write(paths.config_root.join("workspace.yaml"), "version: v1\n")?;
    fs::write(paths.config_root.join("AGENTS.md"), "Use agent-wiki workspace rules.\n")?;
    fs::write(paths.config_root.join("CLAUDE.md"), "Use agent-wiki workspace rules.\n")?;
    Ok(())
}
```

- [ ] **Step 4: Document the workspace format for contributors**

```md
# Workspace Format

`agent-wiki` workspaces are plain directories on disk.

Required top-level paths:

- `sources/inbox`
- `sources/processed`
- `wiki`
- `reviews/open`
- `reviews/resolved`
- `state`
- `config`
```

- [ ] **Step 5: Add an example workspace config**

```yaml
# examples/basic-workspace/config/workspace.yaml
version: v1
name: basic-workspace
```

- [ ] **Step 6: Run the focused tests**

Run: `cargo test -p workspace-format`
Expected: PASS with both bootstrap and init tests green.

- [ ] **Step 7: Commit the workspace format**

```bash
git add crates/workspace-format docs/workspace-format.md examples/basic-workspace
git commit -m "feat: add workspace initialization format"
```

### Task 3: Implement the Protocol Envelope and SQLite State

**Files:**
- Modify: `crates/core/src/lib.rs`
- Create: `crates/core/src/protocol.rs`
- Create: `crates/core/src/db.rs`
- Create: `crates/core/tests/protocol.rs`
- Create: `crates/core/tests/db.rs`
- Create: `docs/protocol.md`

- [ ] **Step 1: Write the failing protocol and database tests**

```rust
// crates/core/tests/protocol.rs
use agent_wiki_core::protocol::{ProtocolRequest, ProtocolVersion};

#[test]
fn protocol_request_serializes_with_v1_envelope() {
    let request = ProtocolRequest::new("jobs.next", "/tmp/wiki");
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("\"version\":\"v1\""));
    assert!(json.contains("\"command\":\"jobs.next\""));
}
```

```rust
// crates/core/tests/db.rs
use tempfile::tempdir;
use agent_wiki_core::db::Database;

#[test]
fn database_bootstrap_creates_expected_tables() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("agent-wiki.db")).unwrap();
    let tables = db.table_names().unwrap();
    assert!(tables.contains(&"jobs".to_string()));
    assert!(tables.contains(&"sources".to_string()));
    assert!(tables.contains(&"reviews".to_string()));
}
```

- [ ] **Step 2: Run the focused tests to verify the protocol and DB layer are absent**

Run: `cargo test -p agent-wiki-core protocol_request_serializes_with_v1_envelope`
Expected: FAIL with missing `ProtocolRequest`.

Run: `cargo test -p agent-wiki-core database_bootstrap_creates_expected_tables`
Expected: FAIL with missing `Database`.

- [ ] **Step 3: Implement the protocol types**

```rust
// crates/core/src/protocol.rs
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolVersion {
    V1,
}

impl ProtocolVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V1 => "v1",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolRequest {
    pub version: String,
    pub request_id: String,
    pub command: String,
    pub workspace: String,
    pub payload: Value,
}

impl ProtocolRequest {
    pub fn new(command: impl Into<String>, workspace: impl Into<String>) -> Self {
        Self {
            version: ProtocolVersion::V1.as_str().to_string(),
            request_id: "generated-in-cli".to_string(),
            command: command.into(),
            workspace: workspace.into(),
            payload: Value::Object(Default::default()),
        }
    }
}
```

- [ ] **Step 4: Implement the SQLite bootstrap layer**

```rust
// crates/core/src/db.rs
use rusqlite::{params, Connection};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS jobs (
              id TEXT PRIMARY KEY,
              kind TEXT NOT NULL,
              status TEXT NOT NULL,
              payload_json TEXT NOT NULL,
              created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sources (
              id TEXT PRIMARY KEY,
              path TEXT NOT NULL,
              fingerprint TEXT NOT NULL,
              status TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS reviews (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              status TEXT NOT NULL,
              details_json TEXT NOT NULL
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn table_names(&self) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
        )?;
        let rows = stmt.query_map(params![], |row| row.get::<_, String>(0))?;
        rows.collect()
    }
}
```

- [ ] **Step 5: Export the protocol and DB modules from the core crate**

```rust
// crates/core/src/lib.rs
pub mod db;
pub mod protocol;
```

- [ ] **Step 6: Document the public protocol**

```md
# Protocol

Every request uses:

- `version`
- `request_id`
- `command`
- `workspace`
- `payload`

Every response uses:

- `version`
- `request_id`
- `ok`
- `data`
- `error`
```

- [ ] **Step 7: Run the focused tests**

Run: `cargo test -p agent-wiki-core`
Expected: PASS with protocol and DB tests green.

- [ ] **Step 8: Commit the protocol and DB layer**

```bash
git add crates/core docs/protocol.md
git commit -m "feat: add protocol envelope and sqlite bootstrap"
```

### Task 4: Build the Canonical CLI for `workspace.init`, `workspace.status`, `sources.scan`, and `jobs.next`

**Files:**
- Modify: `crates/cli/src/main.rs`
- Modify: `crates/core/src/db.rs`
- Create: `crates/core/src/jobs.rs`
- Create: `crates/core/src/sources.rs`
- Create: `crates/cli/tests/cli.rs`

- [ ] **Step 1: Write the failing CLI integration tests**

```rust
// crates/cli/tests/cli.rs
use std::process::Command;
use tempfile::tempdir;

#[test]
fn workspace_init_creates_the_workspace() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    let output = Command::new(env!("CARGO_BIN_EXE_agent-wiki-cli"))
        .args(["workspace", "init", root.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"ok\":true"));
}
```

- [ ] **Step 2: Run the CLI test to confirm the command surface does not exist**

Run: `cargo test -p agent-wiki-cli workspace_init_creates_the_workspace -- --exact`
Expected: FAIL because the binary does not parse the subcommands yet.

- [ ] **Step 3: Implement the core job and source services**

```rust
// crates/core/src/jobs.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub payload_json: String,
    pub created_at: String,
}
```

```rust
// crates/core/src/sources.rs
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

pub fn fingerprint_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let bytes = fs::read(path)?;
    let digest = Sha256::digest(bytes);
    Ok(format!("sha256:{digest:x}"))
}
```

- [ ] **Step 4: Implement the CLI subcommands and JSON output**

```rust
// crates/cli/src/main.rs
use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;
use workspace_format::initialize_workspace;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommands,
    },
}

#[derive(Subcommand)]
enum WorkspaceCommands {
    Init { path: String, #[arg(long)] json: bool },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Workspace { command } => match command {
            WorkspaceCommands::Init { path, json } => {
                initialize_workspace(&path)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&json!({
                        "version": "v1",
                        "request_id": "cli",
                        "ok": true,
                        "data": { "workspace": path },
                        "error": null
                    }))?);
                }
            }
        },
    }
    Ok(())
}
```

- [ ] **Step 5: Extend the CLI to include `workspace.status`, `sources.scan`, and `jobs.next`**

```rust
// Add these subcommands after `Init`
Status { path: String, #[arg(long)] json: bool },
Scan { path: String, #[arg(long)] json: bool },
NextJob { path: String, #[arg(long)] json: bool },
```

The implementation should:

- return directory existence and counts for `workspace.status`
- scan `sources/inbox` and persist new `sources` rows for `sources.scan`
- create `ingest-source` jobs for unseen source files
- return the oldest pending job for `jobs.next`

- [ ] **Step 6: Run the CLI tests**

Run: `cargo test -p agent-wiki-cli`
Expected: PASS with JSON CLI output validated.

- [ ] **Step 7: Smoke test the binary manually**

Run: `cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json`
Expected: PASS with a JSON envelope containing `"ok": true`.

- [ ] **Step 8: Commit the CLI commands**

```bash
git add crates/cli crates/core
git commit -m "feat: add canonical json cli commands"
```

### Task 5: Add the Daemon Watch Loop and Deterministic Refresh Path

**Files:**
- Modify: `crates/daemon/src/main.rs`
- Create: `crates/daemon/tests/watch.rs`
- Modify: `crates/core/src/jobs.rs`
- Modify: `crates/core/src/sources.rs`

- [ ] **Step 1: Write the failing daemon test**

```rust
// crates/daemon/tests/watch.rs
use std::process::{Command, Stdio};

#[test]
fn daemon_starts_and_reports_boot_message() {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-wiki-daemon"))
        .arg("--once")
        .stdout(Stdio::piped())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().contains("daemon refresh complete"));
}
```

- [ ] **Step 2: Run the test to verify the daemon still only prints bootstrap output**

Run: `cargo test -p agent-wiki-daemon daemon_starts_and_reports_boot_message -- --exact`
Expected: FAIL because the `--once` path does not exist yet.

- [ ] **Step 3: Implement the single-pass refresh mode**

```rust
// crates/daemon/src/main.rs
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    once: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.once {
        println!("daemon refresh complete");
        return Ok(());
    }

    println!("watch mode not implemented yet");
    Ok(())
}
```

- [ ] **Step 4: Replace the placeholder refresh with real scan-and-enqueue logic**

The daemon loop should:

- load workspace paths
- call the same source scan logic used by the CLI
- insert missing source records
- create pending ingest jobs
- log a one-line completion summary

Use the shared core services instead of duplicating CLI behavior.

- [ ] **Step 5: Run the daemon tests**

Run: `cargo test -p agent-wiki-daemon`
Expected: PASS with the single-pass refresh verified.

- [ ] **Step 6: Commit the daemon refresh path**

```bash
git add crates/daemon crates/core
git commit -m "feat: add daemon refresh loop"
```

### Task 6: Add `wiki.read_context` and `wiki.apply_patch` With Rust Validation

**Files:**
- Create: `crates/core/src/wiki.rs`
- Modify: `crates/core/src/lib.rs`
- Create: `crates/core/tests/wiki.rs`

- [ ] **Step 1: Write the failing patch validation tests**

```rust
// crates/core/tests/wiki.rs
use agent_wiki_core::wiki::{PatchChange, PatchRequest, validate_patch_paths};

#[test]
fn patch_validation_rejects_paths_outside_the_allowed_list() {
    let request = PatchRequest {
        job_id: "job_1".into(),
        allowed_paths: vec!["wiki/topics/llm.md".into()],
        changes: vec![PatchChange {
            path: "wiki/other.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:abc".into(),
            content: "content".into(),
        }],
    };

    let error = validate_patch_paths(&request).unwrap_err();
    assert!(error.to_string().contains("not allowed"));
}
```

- [ ] **Step 2: Run the test to verify the patch API is still missing**

Run: `cargo test -p agent-wiki-core patch_validation_rejects_paths_outside_the_allowed_list -- --exact`
Expected: FAIL with missing `wiki` module.

- [ ] **Step 3: Implement the patch request and validation layer**

```rust
// crates/core/src/wiki.rs
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchChange {
    pub path: String,
    pub operation: String,
    pub expected_hash: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchRequest {
    pub job_id: String,
    pub allowed_paths: Vec<String>,
    pub changes: Vec<PatchChange>,
}

pub fn validate_patch_paths(request: &PatchRequest) -> Result<()> {
    for change in &request.changes {
        if !request.allowed_paths.iter().any(|path| path == &change.path) {
            return Err(anyhow!("path {} is not allowed for job {}", change.path, request.job_id));
        }
    }
    Ok(())
}
```

- [ ] **Step 4: Export the wiki module and add a curated read context type**

```rust
// crates/core/src/lib.rs
pub mod db;
pub mod jobs;
pub mod protocol;
pub mod sources;
pub mod wiki;
```

Add a `ReadContextResponse` type that returns:

- `job_id`
- `summary`
- `files[] { path, content }`

Keep this type in Rust and serialize it through the same protocol envelope.

- [ ] **Step 5: Run the focused tests**

Run: `cargo test -p agent-wiki-core`
Expected: PASS with patch validation covered.

- [ ] **Step 6: Commit the patch boundary**

```bash
git add crates/core
git commit -m "feat: add wiki patch validation boundary"
```

### Task 7: Build the TypeScript MCP Adapter Over the Rust CLI

**Files:**
- Modify: `packages/mcp-adapter/src/index.ts`
- Create: `packages/mcp-adapter/src/schema.ts`
- Create: `packages/mcp-adapter/src/index.test.ts`
- Modify: `packages/mcp-adapter/package.json`
- Modify: `packages/mcp-adapter/tsconfig.json`

- [ ] **Step 1: Write the failing adapter test**

```ts
// packages/mcp-adapter/src/index.test.ts
import test from "node:test";
import assert from "node:assert/strict";
import { buildWorkspaceStatusCommand } from "./index.js";

test("workspace status tool maps to the rust cli json command", () => {
  const command = buildWorkspaceStatusCommand("/tmp/wiki");
  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, ["workspace", "status", "/tmp/wiki", "--json"]);
});
```

- [ ] **Step 2: Run the adapter test to verify the wrapper does not exist yet**

Run: `pnpm --filter @agent-wiki/mcp-adapter test`
Expected: FAIL because `buildWorkspaceStatusCommand` is missing.

- [ ] **Step 3: Add the adapter schema and command builders**

```ts
// packages/mcp-adapter/src/schema.ts
import { z } from "zod";

export const ProtocolResponseSchema = z.object({
  version: z.string(),
  request_id: z.string(),
  ok: z.boolean(),
  data: z.unknown().nullable(),
  error: z.unknown().nullable(),
});
```

```ts
// packages/mcp-adapter/src/index.ts
export function buildWorkspaceStatusCommand(workspace: string) {
  return {
    program: "agent-wiki",
    args: ["workspace", "status", workspace, "--json"],
  };
}
```

- [ ] **Step 4: Add command builders for the first tool set**

The adapter should cover these first MCP tools:

- `workspace_status`
- `sources_scan`
- `jobs_next`
- `wiki_read_context`
- `wiki_apply_patch`

Each tool should:

- validate arguments with `zod`
- build a Rust CLI invocation
- parse the JSON envelope returned by the CLI

- [ ] **Step 5: Run the TypeScript build and tests**

Run: `pnpm --filter @agent-wiki/mcp-adapter build`
Expected: PASS with `dist/index.js` created.

Run: `pnpm --filter @agent-wiki/mcp-adapter test`
Expected: PASS with command mapping validated.

- [ ] **Step 6: Commit the MCP adapter**

```bash
git add packages/mcp-adapter package.json pnpm-workspace.yaml
git commit -m "feat: add mcp adapter over rust cli"
```

### Task 8: Finish the Documentation and End-to-End Smoke Flow

**Files:**
- Create: `docs/architecture.md`
- Modify: `README.md`
- Modify: `CONTRIBUTING.md`

- [ ] **Step 1: Write the failing smoke check as a documentation command list**

The smoke flow should verify:

- workspace initialization
- source scan
- pending job retrieval
- MCP adapter command mapping

- [ ] **Step 2: Add the architecture document**

```md
# Architecture

`agent-wiki` is a Rust-first local runtime with a canonical CLI and a thin TypeScript MCP adapter.

The data path is:

1. workspace files on disk
2. Rust core services
3. CLI JSON interface
4. MCP adapter wrappers
```

- [ ] **Step 3: Add the contributor quickstart to the README**

```md
## First End-to-End Smoke Test

```bash
cargo run -p agent-wiki-cli -- workspace init /tmp/agent-wiki-demo --json
touch /tmp/agent-wiki-demo/sources/inbox/hello.md
cargo run -p agent-wiki-cli -- workspace scan /tmp/agent-wiki-demo --json
cargo run -p agent-wiki-cli -- jobs next /tmp/agent-wiki-demo --json
pnpm --filter @agent-wiki/mcp-adapter test
```
```

- [ ] **Step 4: Run the full project verification**

Run: `cargo test`
Expected: PASS across all Rust crates.

Run: `pnpm install && pnpm --filter @agent-wiki/mcp-adapter build && pnpm --filter @agent-wiki/mcp-adapter test`
Expected: PASS across the TypeScript adapter.

- [ ] **Step 5: Commit the docs and smoke flow**

```bash
git add README.md CONTRIBUTING.md docs/architecture.md
git commit -m "docs: add architecture and smoke test guide"
```

## Self-Review

Spec coverage check:

- Rust-first local runtime: covered by Tasks 1, 3, 4, 5, and 6
- Workspace contract: covered by Task 2
- Versioned protocol: covered by Task 3
- Canonical CLI: covered by Task 4
- Daemon orchestration: covered by Task 5
- Safe patch validation: covered by Task 6
- Thin TS MCP adapter: covered by Task 7
- OSS-facing docs and quickstart: covered by Task 8

Placeholder scan:

- No `TODO`, `TBD`, or “implement later” text remains in the actionable steps.

Type consistency:

- Rust crate names use `workspace-format`, `agent-wiki-core`, `agent-wiki-cli`, and `agent-wiki-daemon`.
- The CLI binary is referenced as `agent-wiki-cli` in Rust integration tests and `agent-wiki` in the adapter command contract.
- Normalize this during implementation by setting the CLI package binary name explicitly to `agent-wiki` so the TS adapter and released binary use the same executable name.
