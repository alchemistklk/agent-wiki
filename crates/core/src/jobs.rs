use crate::db::Database;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub payload_json: String,
    pub created_at: String,
}

impl JobRecord {
    pub fn payload_value(&self) -> Value {
        serde_json::from_str(&self.payload_json).unwrap_or(Value::Null)
    }
}

pub fn enqueue_ingest_source_job(
    db: &Database,
    source_path: impl AsRef<Path>,
    fingerprint: &str,
    sequence: usize,
) -> anyhow::Result<bool> {
    let payload = json!({
        "path": source_path.as_ref().to_string_lossy(),
        "fingerprint": fingerprint,
    });
    let job = JobRecord {
        id: format!("job-{}", Uuid::new_v4()),
        kind: "ingest-source".to_string(),
        status: "pending".to_string(),
        payload_json: serde_json::to_string(&payload)?,
        created_at: created_at_token(sequence),
    };

    Ok(db.insert_job(&job)?)
}

pub fn next_pending_job(db: &Database) -> anyhow::Result<Option<JobRecord>> {
    Ok(db.next_pending_job()?)
}

fn created_at_token(sequence: usize) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{nanos:020}-{sequence:06}")
}
