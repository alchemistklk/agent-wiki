use crate::db::{Database, SourceWriteOutcome};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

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

pub fn scan_sources(
    db: &mut Database,
    inbox: impl AsRef<Path>,
) -> anyhow::Result<SourceScanSummary> {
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
        match db.record_source_scan_event(&path, &fingerprint, sequence)? {
            SourceWriteOutcome::InsertedAndQueued => {
                summary.created_sources += 1;
                summary.created_jobs += 1;
            }
            SourceWriteOutcome::UpdatedAndQueued => {
                summary.created_jobs += 1;
            }
            SourceWriteOutcome::Unchanged => {}
        }
    }

    Ok(summary)
}
