use std::collections::BTreeMap;
use std::fs;
use std::time::UNIX_EPOCH;

use agent_wiki_core::sync::{SyncCheckpoint, SyncFileSnapshot, sync_checkpoint, sync_status};
use tempfile::tempdir;
use workspace_format::WorkspacePaths;

fn write_checkpoint(root: &std::path::Path, files: BTreeMap<String, SyncFileSnapshot>) {
    let paths = WorkspacePaths::new(root);
    fs::create_dir_all(&paths.state_root).unwrap();
    let checkpoint = SyncCheckpoint {
        version: "v1".to_string(),
        synced_at: "2026-04-21T00:00:00Z".to_string(),
        files,
    };
    fs::write(
        paths.state_root.join("sync-checkpoint.json"),
        serde_json::to_string_pretty(&checkpoint).unwrap(),
    )
    .unwrap();
}

fn snapshot(path: &std::path::Path) -> SyncFileSnapshot {
    let metadata = fs::metadata(path).unwrap();
    SyncFileSnapshot {
        modified_unix_ms: metadata
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
        len: metadata.len(),
    }
}

#[test]
fn unchanged_file_snapshot_does_not_need_sync() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    fs::create_dir_all(&root).unwrap();
    let readme = root.join("README.md");
    fs::write(&readme, "# Sample\n").unwrap();

    write_checkpoint(
        &root,
        BTreeMap::from([("README.md".to_string(), snapshot(&readme))]),
    );

    let status = sync_status(&root).unwrap();

    assert!(!status.needs_sync);
    assert_eq!(status.reason, "unchanged");
    assert!(status.checkpoint_exists);
    assert!(status.changed_files.is_empty());
}

#[test]
fn changed_file_snapshot_needs_sync_and_lists_relative_path() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    fs::create_dir_all(&root).unwrap();
    let readme = root.join("README.md");
    fs::write(&readme, "# Sample\n").unwrap();

    write_checkpoint(
        &root,
        BTreeMap::from([("README.md".to_string(), snapshot(&readme))]),
    );
    fs::write(&readme, "# Sample\n\nUpdated.\n").unwrap();

    let status = sync_status(&root).unwrap();

    assert!(status.needs_sync);
    assert_eq!(status.reason, "changed_files");
    assert_eq!(status.changed_files, vec!["README.md"]);
}

#[test]
fn ignored_folders_do_not_appear_in_changed_files() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(root.join(".agent-wiki/state")).unwrap();
    fs::create_dir_all(root.join("target")).unwrap();
    fs::create_dir_all(root.join("node_modules")).unwrap();
    fs::create_dir_all(root.join("dist")).unwrap();
    fs::write(root.join(".git/config"), "ignored").unwrap();
    fs::write(root.join(".agent-wiki/state/runtime.json"), "ignored").unwrap();
    fs::write(root.join("target/output"), "ignored").unwrap();
    fs::write(root.join("node_modules/package.json"), "ignored").unwrap();
    fs::write(root.join("dist/bundle.js"), "ignored").unwrap();

    write_checkpoint(&root, BTreeMap::new());

    let status = sync_status(&root).unwrap();

    assert!(!status.needs_sync);
    assert!(status.changed_files.is_empty());
}

#[test]
fn sync_checkpoint_writes_current_snapshot_and_clears_status() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("sample");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("README.md"), "# Sample\n").unwrap();
    fs::create_dir_all(root.join("target")).unwrap();
    fs::write(root.join("target/output"), "ignored").unwrap();

    let checkpoint = sync_checkpoint(&root).unwrap();

    assert_eq!(checkpoint.version, "v1");
    assert_eq!(checkpoint.tracked_files, 1);
    assert_eq!(checkpoint.ignored_directories, vec!["target"]);
    assert!(checkpoint.checkpoint_path.is_file());

    let status = sync_status(&root).unwrap();
    assert!(!status.needs_sync);
    assert_eq!(status.reason, "unchanged");
    assert!(status.changed_files.is_empty());
}
