use std::fs;
use std::process::Command;

use agent_wiki_core::db::Database;
use rusqlite::{Connection, params};
use serde_json::Value;
use tempfile::tempdir;

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_agent-wiki"))
        .args(args)
        .output()
        .unwrap()
}

fn parse_json(stdout: &[u8]) -> Value {
    serde_json::from_slice(stdout).unwrap()
}

#[test]
fn workspace_init_creates_the_workspace() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    let workspace_root = root.join(".agent-wiki");

    let output = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert_eq!(json["version"], "v1");
    assert!(json["request_id"].as_str().unwrap().len() > 0);
    assert!(json["ok"].as_bool().unwrap());
    assert!(json["error"].is_null());
    assert_eq!(
        json["data"]["workspace"]["root"].as_str(),
        Some(workspace_root.to_string_lossy().as_ref())
    );
    assert!(workspace_root.join("sources/inbox").is_dir());
    assert!(workspace_root.join("state").is_dir());
    assert!(workspace_root.join("config/workspace.yaml").is_file());
}

#[test]
fn workspace_status_reports_directory_and_count_information() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    let output = run_cli(&["workspace", "status", root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(json["data"]["workspace"]["exists"], true);
    assert_eq!(json["data"]["counts"]["sources"], 0);
    assert_eq!(json["data"]["counts"]["jobs"], 0);
    assert_eq!(json["data"]["counts"]["pending_jobs"], 0);
}

#[test]
fn sync_status_without_checkpoint_reports_missing_checkpoint() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    let output = run_cli(&["sync", "status", root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(json["data"]["sync"]["needs_sync"], true);
    assert_eq!(json["data"]["sync"]["reason"], "missing_checkpoint");
    assert_eq!(json["data"]["sync"]["checkpoint_exists"], false);
    assert_eq!(
        json["data"]["sync"]["checkpoint_path"].as_str(),
        Some(
            root.join(".agent-wiki/state/sync-checkpoint.json")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(
        json["data"]["sync"]["changed_files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|path| path == "AGENTS.md")
    );
}

#[test]
fn sync_status_accepts_workspace_root_path() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    let workspace_root = root.join(".agent-wiki");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    let output = run_cli(&["sync", "status", workspace_root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(
        json["data"]["workspace"]["root"].as_str(),
        Some(workspace_root.to_string_lossy().as_ref())
    );
    assert_eq!(
        json["data"]["sync"]["checkpoint_path"].as_str(),
        Some(
            root.join(".agent-wiki/state/sync-checkpoint.json")
                .to_string_lossy()
                .as_ref()
        )
    );
}

#[test]
fn sync_checkpoint_writes_checkpoint_and_reports_summary() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());
    fs::write(root.join("README.md"), "# Sample\n").unwrap();

    let checkpoint = run_cli(&["sync", "checkpoint", root.to_str().unwrap(), "--json"]);

    assert!(checkpoint.status.success());
    let json = parse_json(&checkpoint.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(
        json["data"]["sync"]["checkpoint_path"].as_str(),
        Some(
            root.join(".agent-wiki/state/sync-checkpoint.json")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(json["data"]["sync"]["tracked_files"].as_u64().unwrap() > 0);

    let status = run_cli(&["sync", "status", root.to_str().unwrap(), "--json"]);
    let status_json = parse_json(&status.stdout);
    assert_eq!(status_json["data"]["sync"]["needs_sync"], false);
}

#[test]
fn sources_scan_indexes_new_files_and_creates_jobs() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    fs::write(
        root.join(".agent-wiki/sources/inbox/article.md"),
        "# Hello\n",
    )
    .unwrap();

    let output = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(json["data"]["scan"]["created_sources"], 1);
    assert_eq!(json["data"]["scan"]["created_jobs"], 1);

    let status = run_cli(&["workspace", "status", root.to_str().unwrap(), "--json"]);
    let status_json = parse_json(&status.stdout);
    assert_eq!(status_json["data"]["counts"]["sources"], 1);
    assert_eq!(status_json["data"]["counts"]["jobs"], 1);
    assert_eq!(status_json["data"]["counts"]["pending_jobs"], 1);
}

#[test]
fn jobs_next_returns_oldest_pending_job() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    fs::write(root.join(".agent-wiki/sources/inbox/first.md"), "# First\n").unwrap();
    fs::write(
        root.join(".agent-wiki/sources/inbox/second.md"),
        "# Second\n",
    )
    .unwrap();

    let scan = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);
    assert!(scan.status.success());

    let output = run_cli(&["jobs", "next", root.to_str().unwrap(), "--json"]);

    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert!(json["ok"].as_bool().unwrap());
    assert_eq!(json["data"]["job"]["kind"], "ingest-source");
    assert_eq!(json["data"]["job"]["status"], "pending");
    assert_eq!(
        json["data"]["job"]["payload"]["path"].as_str(),
        Some(
            root.join(".agent-wiki/sources/inbox/first.md")
                .to_string_lossy()
                .as_ref()
        )
    );
}

#[test]
fn jobs_next_returns_true_oldest_job_across_mixed_created_at_formats() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    let db_path = root.join(".agent-wiki/state/jobs.db");
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE jobs (
              id TEXT PRIMARY KEY,
              kind TEXT NOT NULL,
              status TEXT NOT NULL,
              payload_json TEXT NOT NULL,
              created_at TEXT NOT NULL
            );
            CREATE TABLE sources (
              id TEXT PRIMARY KEY,
              path TEXT NOT NULL,
              fingerprint TEXT NOT NULL,
              status TEXT NOT NULL
            );
            CREATE TABLE reviews (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              status TEXT NOT NULL,
              details_json TEXT NOT NULL
            );
            CREATE UNIQUE INDEX idx_jobs_kind_payload_unique
              ON jobs(kind, payload_json);
            ",
        )
        .unwrap();

        conn.execute(
            "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "job-legacy",
                "ingest-source",
                "pending",
                "{\"path\":\"/tmp/wiki/legacy.md\"}",
                "2026-04-17T10:00:00Z"
            ],
        )
        .unwrap();
    }

    let db = Database::open(&db_path).unwrap();
    db.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-new",
            "ingest-source",
            "pending",
            "source:/tmp/wiki/new.md#revision:2",
            "{\"path\":\"/tmp/wiki/new.md\"}",
            "01776520739873828000-000000"
        ],
    )
    .unwrap();
    drop(db);

    let output = run_cli(&["jobs", "next", root.to_str().unwrap(), "--json"]);
    assert!(output.status.success());
    let json = parse_json(&output.stdout);
    assert_eq!(json["data"]["job"]["id"], "job-legacy");
    assert_eq!(json["data"]["job"]["created_at"], "2026-04-17T10:00:00Z");

    let conn = Connection::open(&db_path).unwrap();
    conn.execute("DELETE FROM jobs WHERE id = ?1", params!["job-legacy"])
        .unwrap();
    conn.execute("DELETE FROM jobs WHERE id = ?1", params!["job-new"])
        .unwrap();
    conn.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-suffix-2",
            "ingest-source",
            "pending",
            "source:/tmp/wiki/new.md#revision:3",
            "{\"path\":\"/tmp/wiki/new.md\",\"sequence\":2}",
            "01776521095743680000-000002"
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-suffix-1",
            "ingest-source",
            "pending",
            "source:/tmp/wiki/new.md#revision:4",
            "{\"path\":\"/tmp/wiki/new.md\",\"sequence\":1}",
            "01776521095743680000-000001"
        ],
    )
    .unwrap();
    drop(conn);

    let fifo_output = run_cli(&["jobs", "next", root.to_str().unwrap(), "--json"]);
    assert!(fifo_output.status.success());
    let fifo_json = parse_json(&fifo_output.stdout);
    assert_eq!(fifo_json["data"]["job"]["id"], "job-suffix-1");
    assert_eq!(
        fifo_json["data"]["job"]["created_at"],
        "01776521095743680000-000001"
    );
}

#[test]
fn sources_scan_requeues_after_a_b_a_content_cycle() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    let article = root.join(".agent-wiki/sources/inbox/article.md");
    fs::write(&article, "# First\n").unwrap();

    let first_scan = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);
    assert!(first_scan.status.success());
    let first_json = parse_json(&first_scan.stdout);
    assert_eq!(first_json["data"]["scan"]["created_sources"], 1);
    assert_eq!(first_json["data"]["scan"]["created_jobs"], 1);

    fs::write(&article, "# Second\n").unwrap();

    let second_scan = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);
    assert!(second_scan.status.success());
    let second_json = parse_json(&second_scan.stdout);
    assert_eq!(second_json["data"]["scan"]["created_sources"], 0);
    assert_eq!(second_json["data"]["scan"]["created_jobs"], 1);

    fs::write(&article, "# First\n").unwrap();

    let third_scan = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);
    assert!(third_scan.status.success());
    let third_json = parse_json(&third_scan.stdout);
    assert_eq!(third_json["data"]["scan"]["created_sources"], 0);
    assert_eq!(third_json["data"]["scan"]["created_jobs"], 1);

    let status = run_cli(&["workspace", "status", root.to_str().unwrap(), "--json"]);
    let status_json = parse_json(&status.stdout);
    assert_eq!(status_json["data"]["counts"]["sources"], 1);
    assert_eq!(status_json["data"]["counts"]["jobs"], 3);
    assert_eq!(status_json["data"]["counts"]["pending_jobs"], 3);
}

#[test]
fn workspace_status_and_jobs_next_do_not_mutate_database_bytes() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");

    let init = run_cli(&["workspace", "init", root.to_str().unwrap(), "--json"]);
    assert!(init.status.success());

    fs::write(
        root.join(".agent-wiki/sources/inbox/article.md"),
        "# Hello\n",
    )
    .unwrap();
    let scan = run_cli(&["sources", "scan", root.to_str().unwrap(), "--json"]);
    assert!(scan.status.success());

    let db_path = root.join(".agent-wiki/state/jobs.db");
    let before = fs::read(&db_path).unwrap();

    let status = run_cli(&["workspace", "status", root.to_str().unwrap(), "--json"]);
    assert!(status.status.success());
    let after_status = fs::read(&db_path).unwrap();
    assert_eq!(before, after_status);

    let next = run_cli(&["jobs", "next", root.to_str().unwrap(), "--json"]);
    assert!(next.status.success());
    let after_next = fs::read(&db_path).unwrap();
    assert_eq!(before, after_next);
}

#[test]
fn malformed_cli_invocations_return_canonical_json_errors() {
    let output = run_cli(&["workspace"]);

    assert!(!output.status.success());
    let json = parse_json(&output.stdout);
    assert_eq!(json["version"], "v1");
    assert!(!json["ok"].as_bool().unwrap());
    assert!(json["error"]["message"].as_str().unwrap().contains("Usage"));
}
