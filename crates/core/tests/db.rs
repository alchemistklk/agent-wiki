use agent_wiki_core::db::Database;
use rusqlite::{Connection, params};
use tempfile::tempdir;

#[test]
fn database_bootstrap_creates_expected_tables() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("agent-wiki.db")).unwrap();
    let tables = db.table_names().unwrap();

    assert!(tables.contains(&"jobs".to_string()));
    assert!(tables.contains(&"sources".to_string()));
    assert!(tables.contains(&"reviews".to_string()));
}

#[test]
fn database_bootstrap_adds_duplicate_prevention_indexes() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("agent-wiki.db");
    let db = Database::open(&db_path).unwrap();
    drop(db);

    let conn = Connection::open(&db_path).unwrap();

    let source_indexes = conn
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_sources_path_unique'")
        .unwrap()
        .query_row(params![], |row| row.get::<_, Option<String>>(0))
        .unwrap();
    assert!(source_indexes.is_some());

    let job_indexes = conn
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_jobs_kind_payload_unique'")
        .unwrap()
        .query_row(params![], |row| row.get::<_, Option<String>>(0))
        .unwrap();
    assert!(job_indexes.is_some());
}

#[test]
fn duplicate_source_rows_and_duplicate_jobs_are_rejected() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("agent-wiki.db");
    let db = Database::open(&db_path).unwrap();
    drop(db);

    let conn = Connection::open(&db_path).unwrap();

    conn.execute(
        "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
        params!["source-1", "/tmp/wiki/a.md", "sha256:1", "new"],
    )
    .unwrap();
    let duplicate_source = conn.execute(
        "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
        params!["source-2", "/tmp/wiki/a.md", "sha256:2", "new"],
    );
    assert!(duplicate_source.is_err());

    conn.execute(
        "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            "job-1",
            "ingest-source",
            "pending",
            "{\"path\":\"/tmp/wiki/a.md\"}",
            "2026-04-18T00:00:00Z"
        ],
    )
    .unwrap();
    let duplicate_job = conn.execute(
        "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            "job-2",
            "ingest-source",
            "pending",
            "{\"path\":\"/tmp/wiki/a.md\"}",
            "2026-04-18T00:01:00Z"
        ],
    );
    assert!(duplicate_job.is_err());
}
