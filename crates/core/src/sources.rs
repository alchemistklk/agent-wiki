use crate::db::Database;
use crate::jobs::enqueue_ingest_source_job;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRecord {
    pub id: String,
    pub path: String,
    pub fingerprint: String,
    pub status: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceScanSummary {
    pub examined: usize,
    pub created_sources: usize,
    pub created_jobs: usize,
}

pub fn fingerprint_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let bytes = fs::read(path)?;
    let digest = Sha256::digest(bytes);
    Ok(format!("sha256:{digest:x}"))
}

pub fn scan_sources(db: &Database, inbox: impl AsRef<Path>) -> anyhow::Result<SourceScanSummary> {
    let inbox = inbox.as_ref();
    if !inbox.exists() {
        return Ok(SourceScanSummary::default());
    }

    let mut entries: Vec<PathBuf> = fs::read_dir(inbox)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file())
        .collect();
    entries.sort();

    let mut summary = SourceScanSummary::default();
    for (sequence, path) in entries.into_iter().enumerate() {
        summary.examined += 1;
        let fingerprint = fingerprint_file(&path)?;
        let source = SourceRecord {
            id: format!("source-{}", Uuid::new_v4()),
            path: path.to_string_lossy().into_owned(),
            fingerprint: fingerprint.clone(),
            status: "new".to_string(),
        };

        if db.insert_source(&source)? {
            summary.created_sources += 1;
            if enqueue_ingest_source_job(db, &path, &fingerprint, sequence)? {
                summary.created_jobs += 1;
            }
        }
    }

    Ok(summary)
}
