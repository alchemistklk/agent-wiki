use std::fs;

use agent_wiki_core::{db::Database, sources};
use rusqlite::params;
use tempfile::tempdir;
use workspace_format::{WorkspacePaths, initialize_workspace};

#[test]
fn source_scan_rolls_back_when_job_enqueue_conflicts() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    initialize_workspace(&root).unwrap();
    let paths = WorkspacePaths::new(&root);

    let file_path = paths.sources_inbox.join("article.md");
    fs::write(&file_path, "# Hello\n").unwrap();

    let db_path = paths.state_root.join("jobs.db");
    let mut db = Database::open(&db_path).unwrap();
    let fingerprint = sources::fingerprint_file(&file_path).unwrap();
    let payload_json = serde_json::json!({
        "path": file_path.to_string_lossy(),
        "fingerprint": fingerprint,
    })
    .to_string();

    db.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-existing",
            "ingest-source",
            "pending",
            format!("source:{}#revision:1", file_path.to_string_lossy()),
            payload_json,
            "2026-04-18T00:00:00Z"
        ],
    )
    .unwrap();

    let result = sources::scan_sources(&mut db, &paths.sources_inbox);
    assert!(result.is_err());
    drop(db);

    let db = Database::open_read_only(&db_path).unwrap();
    let counts = db.workspace_counts().unwrap();
    assert_eq!(counts.sources, 0);
    assert_eq!(counts.jobs, 1);
}
