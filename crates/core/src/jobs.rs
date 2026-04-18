use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const INGEST_SOURCE_JOB_KIND: &str = "ingest-source";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub queue_key: String,
    pub payload_json: String,
    pub created_at: String,
}

impl JobRecord {
    pub fn payload_value(&self) -> Value {
        serde_json::from_str(&self.payload_json).unwrap_or(Value::Null)
    }
}

pub fn enqueue_ingest_source_job(
    source_path: impl AsRef<Path>,
    fingerprint: &str,
    source_revision: i64,
    sequence: usize,
) -> JobRecord {
    let queue_key = source_queue_key(source_path.as_ref(), source_revision);
    let payload = json!({
        "path": source_path.as_ref().to_string_lossy(),
        "fingerprint": fingerprint,
        "source_revision": source_revision,
    });
    let job = JobRecord {
        id: format!("job-{}", Uuid::new_v4()),
        kind: INGEST_SOURCE_JOB_KIND.to_string(),
        status: "pending".to_string(),
        queue_key,
        payload_json: serde_json::to_string(&payload).expect("json payload serializes"),
        created_at: created_at_token(sequence),
    };

    job
}

pub fn source_queue_key(path: impl AsRef<Path>, source_revision: i64) -> String {
    format!(
        "source:{}#revision:{}",
        path.as_ref().to_string_lossy(),
        source_revision
    )
}

fn created_at_token(sequence: usize) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{nanos:020}-{sequence:06}")
}
