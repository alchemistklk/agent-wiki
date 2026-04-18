use crate::jobs::JobRecord;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::path::Path;

pub struct Database {
    conn: Connection,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorkspaceCounts {
    pub sources: i64,
    pub jobs: i64,
    pub pending_jobs: i64,
    pub reviews: i64,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let mut conn = Connection::open(path)?;
        register_canonical_json(&conn)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS jobs (
              id TEXT PRIMARY KEY,
              kind TEXT NOT NULL,
              status TEXT NOT NULL,
              queue_key TEXT NOT NULL DEFAULT '',
              payload_json TEXT NOT NULL,
              created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sources (
              id TEXT PRIMARY KEY,
              path TEXT NOT NULL,
              fingerprint TEXT NOT NULL,
              revision INTEGER NOT NULL DEFAULT 1,
              status TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS reviews (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              status TEXT NOT NULL,
              details_json TEXT NOT NULL
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_sources_path_unique
              ON sources(path);
            ",
        )?;
        ensure_column(&conn, "jobs", "queue_key", "TEXT NOT NULL DEFAULT ''")?;
        ensure_column(&conn, "sources", "revision", "INTEGER NOT NULL DEFAULT 1")?;
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE jobs SET queue_key = canonical_json(payload_json) WHERE queue_key = ''",
            params![],
        )?;
        reconcile_legacy_duplicate_jobs(&tx)?;
        tx.execute_batch(
            "
            DROP INDEX IF EXISTS idx_jobs_kind_payload_unique;
            DROP INDEX IF EXISTS idx_jobs_kind_queue_unique;
            CREATE UNIQUE INDEX IF NOT EXISTS idx_jobs_kind_queue_unique
              ON jobs(kind, queue_key);
            ",
        )?;
        tx.commit()?;
        Ok(Self { conn })
    }

    pub fn open_read_only(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        register_canonical_json(&conn)?;
        Ok(Self { conn })
    }

    pub fn table_names(&self) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
        let rows = stmt.query_map(params![], |row| row.get::<_, String>(0))?;
        rows.collect()
    }

    pub fn execute<P: rusqlite::Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize> {
        self.conn.execute(sql, params)
    }

    pub fn workspace_counts(&self) -> rusqlite::Result<WorkspaceCounts> {
        Ok(WorkspaceCounts {
            sources: self
                .conn
                .query_row("SELECT COUNT(*) FROM sources", params![], |row| row.get(0))?,
            jobs: self
                .conn
                .query_row("SELECT COUNT(*) FROM jobs", params![], |row| row.get(0))?,
            pending_jobs: self.conn.query_row(
                "SELECT COUNT(*) FROM jobs WHERE status = 'pending'",
                params![],
                |row| row.get(0),
            )?,
            reviews: self
                .conn
                .query_row("SELECT COUNT(*) FROM reviews", params![], |row| row.get(0))?,
        })
    }

    pub fn record_source_scan_event(
        &mut self,
        path: impl AsRef<Path>,
        fingerprint: &str,
        sequence: usize,
    ) -> rusqlite::Result<SourceWriteOutcome> {
        let path = path.as_ref().to_string_lossy().into_owned();
        let tx = self.conn.transaction()?;
        let existing = tx
            .query_row(
                "SELECT id, fingerprint, revision FROM sources WHERE path = ?1",
                params![&path],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;

        let outcome = match existing {
            None => {
                let revision = 1_i64;
                let source_id = format!("source-{}", uuid::Uuid::new_v4());
                let job =
                    crate::jobs::enqueue_ingest_source_job(&path, fingerprint, revision, sequence);
                let source_status = "new";
                tx.execute(
                    "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
                    params![&source_id, &path, fingerprint, source_status],
                )?;
                tx.execute(
                    "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        &job.id,
                        &job.kind,
                        &job.status,
                        &job.queue_key,
                        &job.payload_json,
                        &job.created_at
                    ],
                )?;
                SourceWriteOutcome::InsertedAndQueued
            }
            Some((_source_id, existing_fingerprint, _revision))
                if existing_fingerprint == fingerprint =>
            {
                SourceWriteOutcome::Unchanged
            }
            Some((source_id, _existing_fingerprint, revision)) => {
                let next_revision = revision + 1;
                let job = crate::jobs::enqueue_ingest_source_job(
                    &path,
                    fingerprint,
                    next_revision,
                    sequence,
                );
                tx.execute(
                    "UPDATE sources SET fingerprint = ?1, revision = ?2, status = ?3 WHERE id = ?4",
                    params![fingerprint, next_revision, "updated", source_id],
                )?;
                tx.execute(
                    "INSERT INTO jobs (id, kind, status, queue_key, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        &job.id,
                        &job.kind,
                        &job.status,
                        &job.queue_key,
                        &job.payload_json,
                        &job.created_at
                    ],
                )?;
                SourceWriteOutcome::UpdatedAndQueued
            }
        };

        tx.commit()?;
        Ok(outcome)
    }

    pub fn next_pending_job(&self) -> rusqlite::Result<Option<JobRecord>> {
        let select = if self.jobs_table_has_queue_key()? {
            "
            SELECT id, kind, status, queue_key, payload_json, created_at
            FROM jobs
            WHERE status = 'pending'
            ORDER BY created_at ASC, id ASC
            LIMIT 1
            "
        } else {
            "
            SELECT id, kind, status, canonical_json(payload_json) AS queue_key, payload_json, created_at
            FROM jobs
            WHERE status = 'pending'
            ORDER BY created_at ASC, id ASC
            LIMIT 1
            "
        };

        self.conn
            .query_row(select, params![], |row| {
                Ok(JobRecord {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    status: row.get(2)?,
                    queue_key: row.get(3)?,
                    payload_json: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .optional()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceWriteOutcome {
    InsertedAndQueued,
    UpdatedAndQueued,
    Unchanged,
}

fn canonical_json_string(input: &str) -> Result<String, serde_json::Error> {
    let value: Value = serde_json::from_str(input)?;
    let normalized = canonicalize_value(value);
    serde_json::to_string(&normalized)
}

fn canonicalize_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (key, value) in map {
                sorted.insert(key, canonicalize_value(value));
            }
            Value::Object(Map::from_iter(sorted))
        }
        Value::Array(values) => Value::Array(values.into_iter().map(canonicalize_value).collect()),
        other => other,
    }
}

fn reconcile_legacy_duplicate_jobs(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        DELETE FROM jobs
        WHERE rowid IN (
          SELECT rowid FROM (
            SELECT
              rowid,
              ROW_NUMBER() OVER (
                PARTITION BY kind, queue_key
                ORDER BY created_at ASC, id ASC, rowid ASC
              ) AS rn
            FROM jobs
          )
          WHERE rn > 1
        );
        ",
    )
}

fn ensure_column(
    conn: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = stmt
        .query_map(params![], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if !columns.iter().any(|name| name == column) {
        conn.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN {column} {definition};"
        ))?;
    }
    Ok(())
}

fn register_canonical_json(conn: &Connection) -> rusqlite::Result<()> {
    conn.create_scalar_function(
        "canonical_json",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let text = ctx.get::<String>(0)?;
            canonical_json_string(&text).map_err(|err| {
                rusqlite::Error::UserFunctionError(Box::new(err) as Box<dyn StdError + Send + Sync>)
            })
        },
    )
}

impl Database {
    fn jobs_table_has_queue_key(&self) -> rusqlite::Result<bool> {
        let mut stmt = self.conn.prepare("PRAGMA table_info(jobs)")?;
        let columns = stmt
            .query_map(params![], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(columns.iter().any(|column| column == "queue_key"))
    }
}
