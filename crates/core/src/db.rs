use crate::jobs::JobRecord;
use crate::sources::SourceRecord;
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
        conn.create_scalar_function(
            "canonical_json",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| {
                let text = ctx.get::<String>(0)?;
                canonical_json_string(&text).map_err(|err| {
                    rusqlite::Error::UserFunctionError(
                        Box::new(err) as Box<dyn StdError + Send + Sync>
                    )
                })
            },
        )?;
        let tx = conn.transaction()?;
        tx.execute_batch(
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
            CREATE UNIQUE INDEX IF NOT EXISTS idx_sources_path_unique
              ON sources(path);
            DROP INDEX IF EXISTS idx_jobs_kind_payload_unique;
            ",
        )?;
        reconcile_legacy_duplicate_jobs(&tx)?;
        tx.execute_batch(
            "
            CREATE UNIQUE INDEX IF NOT EXISTS idx_jobs_kind_payload_unique
              ON jobs(kind, canonical_json(payload_json));
            ",
        )?;
        tx.commit()?;
        Ok(Self { conn })
    }

    pub fn open_read_only(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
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

    pub fn upsert_source_and_enqueue_job(
        &mut self,
        source: &SourceRecord,
        job: &JobRecord,
    ) -> rusqlite::Result<SourceWriteOutcome> {
        let tx = self.conn.transaction()?;
        let existing = tx
            .query_row(
                "SELECT id, fingerprint FROM sources WHERE path = ?1",
                params![&source.path],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?;

        let outcome = match existing {
            None => {
                tx.execute(
                    "INSERT INTO sources (id, path, fingerprint, status) VALUES (?1, ?2, ?3, ?4)",
                    params![
                        &source.id,
                        &source.path,
                        &source.fingerprint,
                        &source.status
                    ],
                )?;
                tx.execute(
                    "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        &job.id,
                        &job.kind,
                        &job.status,
                        &job.payload_json,
                        &job.created_at
                    ],
                )?;
                SourceWriteOutcome::InsertedAndQueued
            }
            Some((_source_id, existing_fingerprint))
                if existing_fingerprint == source.fingerprint =>
            {
                SourceWriteOutcome::Unchanged
            }
            Some((source_id, _)) => {
                tx.execute(
                    "UPDATE sources SET fingerprint = ?1, status = ?2 WHERE id = ?3",
                    params![&source.fingerprint, "updated", source_id],
                )?;
                tx.execute(
                    "INSERT INTO jobs (id, kind, status, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        &job.id,
                        &job.kind,
                        &job.status,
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
        self.conn
            .query_row(
                "
                SELECT id, kind, status, payload_json, created_at
                FROM jobs
                WHERE status = 'pending'
                ORDER BY created_at ASC, id ASC
                LIMIT 1
                ",
                params![],
                |row| {
                    Ok(JobRecord {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        status: row.get(2)?,
                        payload_json: row.get(3)?,
                        created_at: row.get(4)?,
                    })
                },
            )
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
                PARTITION BY kind, canonical_json(payload_json)
                ORDER BY created_at ASC, id ASC, rowid ASC
              ) AS rn
            FROM jobs
          )
          WHERE rn > 1
        );
        ",
    )
}
