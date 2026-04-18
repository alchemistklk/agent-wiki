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
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_jobs_kind_queue_unique'")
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

    db.execute(
        "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
        params!["source-1", "/tmp/wiki/a.md", "sha256:1", "new"],
    )
    .unwrap();
    let duplicate_source = db.execute(
        "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
        params!["source-2", "/tmp/wiki/a.md", "sha256:2", "new"],
    );
    assert!(duplicate_source.is_err());

    db.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-1",
            "ingest-source",
            "pending",
            "source:/tmp/wiki/a.md#revision:1",
            "{\"path\":\"/tmp/wiki/a.md\",\"priority\":1}",
            "2026-04-18T00:00:00Z"
        ],
    )
    .unwrap();
    let duplicate_job = db.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-2",
            "ingest-source",
            "pending",
            "source:/tmp/wiki/a.md#revision:1",
            "{\n  \"priority\": 1,\n  \"path\": \"/tmp/wiki/a.md\"\n}",
            "2026-04-18T00:01:00Z"
        ],
    );
    assert!(duplicate_job.is_err());
}

#[test]
fn reopening_a_pre_fix_database_upgrades_job_identity() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("agent-wiki.db");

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
            CREATE UNIQUE INDEX idx_jobs_kind_payload_unique
              ON jobs(kind, payload_json);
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
            ",
        )
        .unwrap();

        conn.execute(
            "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "job-1",
                "ingest-source",
                "pending",
                "{\"path\":\"/tmp/wiki/a.md\",\"priority\":1}",
                "2026-04-18T00:00:00Z"
            ],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                "job-2",
                "ingest-source",
                "pending",
                "{\n  \"priority\": 1,\n  \"path\": \"/tmp/wiki/a.md\"\n}",
                "2026-04-18T00:01:00Z"
            ],
        )
        .unwrap();
    }

    let db = Database::open(&db_path).unwrap();

    let conn = Connection::open(&db_path).unwrap();
    let index_sql: Option<String> = conn
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_jobs_kind_queue_unique'")
        .unwrap()
        .query_row(params![], |row| row.get::<_, Option<String>>(0))
        .unwrap();
    let index_sql = index_sql.unwrap();
    assert!(index_sql.contains("queue_key"));

    let remaining_jobs: Vec<(String, String)> = conn
        .prepare("SELECT id, created_at FROM jobs ORDER BY created_at ASC, id ASC")
        .unwrap()
        .query_map(params![], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        remaining_jobs,
        vec![("job-1".to_string(), "2026-04-18T00:00:00Z".to_string())]
    );

    let duplicate_job = db.execute(
        "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            "job-3",
            "ingest-source",
            "pending",
            "{\"path\":\"/tmp/wiki/a.md\",\"priority\":1}",
            "{\n  \"priority\": 1,\n  \"path\": \"/tmp/wiki/a.md\"\n}",
            "2026-04-18T00:02:00Z"
        ],
    );
    assert!(duplicate_job.is_err());
}
