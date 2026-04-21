use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use workspace_format::{WorkspacePaths, resolve_project_root};

pub const SYNC_CHECKPOINT_FILE: &str = "sync-checkpoint.json";
pub const SYNC_INSTRUCTIONS: &str = "Inspect all project changes since the previous checkpoint and consolidate durable facts into .agent-wiki/wiki before ending substantial work.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncCheckpoint {
    pub version: String,
    pub synced_at: String,
    pub files: BTreeMap<String, SyncFileSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFileSnapshot {
    pub modified_unix_ms: u128,
    pub len: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatus {
    pub needs_sync: bool,
    pub reason: String,
    pub checkpoint_exists: bool,
    pub checkpoint_path: PathBuf,
    pub changed_files: Vec<String>,
    pub instructions: String,
}

pub fn sync_status(project_root: impl AsRef<Path>) -> Result<SyncStatus> {
    let project_root = resolve_project_root(project_root);
    let paths = WorkspacePaths::new(&project_root);
    let checkpoint_path = paths.state_root.join(SYNC_CHECKPOINT_FILE);
    let current_files = snapshot_project_files(&project_root)?;

    if !checkpoint_path.exists() {
        return Ok(SyncStatus {
            needs_sync: true,
            reason: "missing_checkpoint".to_string(),
            checkpoint_exists: false,
            checkpoint_path,
            changed_files: current_files.keys().cloned().collect(),
            instructions: SYNC_INSTRUCTIONS.to_string(),
        });
    }

    let checkpoint = read_checkpoint(&checkpoint_path)?;
    let changed_files = changed_files(&checkpoint.files, &current_files);
    let needs_sync = !changed_files.is_empty();
    let reason = if needs_sync {
        "changed_files"
    } else {
        "unchanged"
    };

    Ok(SyncStatus {
        needs_sync,
        reason: reason.to_string(),
        checkpoint_exists: true,
        checkpoint_path,
        changed_files,
        instructions: SYNC_INSTRUCTIONS.to_string(),
    })
}

fn read_checkpoint(path: &Path) -> Result<SyncCheckpoint> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("failed to read sync checkpoint: {}", path.display()))?;
    serde_json::from_str(&contents)
        .with_context(|| format!("failed to parse sync checkpoint: {}", path.display()))
}

fn changed_files(
    checkpoint_files: &BTreeMap<String, SyncFileSnapshot>,
    current_files: &BTreeMap<String, SyncFileSnapshot>,
) -> Vec<String> {
    let mut changed = BTreeSet::new();

    for (path, current) in current_files {
        if checkpoint_files.get(path) != Some(current) {
            changed.insert(path.clone());
        }
    }

    for path in checkpoint_files.keys() {
        if !current_files.contains_key(path) {
            changed.insert(path.clone());
        }
    }

    changed.into_iter().collect()
}

fn snapshot_project_files(project_root: &Path) -> Result<BTreeMap<String, SyncFileSnapshot>> {
    let mut files = BTreeMap::new();
    collect_project_files(project_root, project_root, &mut files)?;
    Ok(files)
}

fn collect_project_files(
    project_root: &Path,
    dir: &Path,
    files: &mut BTreeMap<String, SyncFileSnapshot>,
) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }

    let mut entries = fs::read_dir(dir)
        .with_context(|| format!("failed to read directory: {}", dir.display()))?
        .collect::<std::result::Result<Vec<_>, _>>()
        .with_context(|| format!("failed to read directory entry: {}", dir.display()))?;
    entries.sort_by_key(|entry| entry.path());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to inspect file type: {}", path.display()))?;

        if file_type.is_dir() {
            if should_ignore_dir(project_root, &path) {
                continue;
            }
            collect_project_files(project_root, &path, files)?;
            continue;
        }

        if !file_type.is_file() {
            continue;
        }

        let metadata = entry
            .metadata()
            .with_context(|| format!("failed to inspect file metadata: {}", path.display()))?;
        let relative_path = path
            .strip_prefix(project_root)
            .with_context(|| {
                format!(
                    "failed to resolve project-relative path: {}",
                    path.display()
                )
            })?
            .to_string_lossy()
            .replace('\\', "/");

        files.insert(
            relative_path,
            SyncFileSnapshot {
                modified_unix_ms: metadata_modified_unix_ms(&metadata),
                len: metadata.len(),
            },
        );
    }

    Ok(())
}

fn should_ignore_dir(project_root: &Path, path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    if matches!(
        name,
        Some(".git" | "target" | "node_modules" | "dist" | "build" | ".next")
    ) {
        return true;
    }

    path.strip_prefix(project_root)
        .ok()
        .is_some_and(|relative| relative == Path::new(".agent-wiki/state"))
}

fn metadata_modified_unix_ms(metadata: &fs::Metadata) -> u128 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or_default()
}
