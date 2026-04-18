use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use workspace_format::{initialize_workspace, WorkspacePaths};

fn unique_temp_dir() -> PathBuf {
    let mut dir = std::env::temp_dir();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    dir.push(format!(
        "agent-wiki-workspace-format-{}-{stamp}",
        std::process::id()
    ));
    dir
}

#[test]
fn initialize_workspace_creates_required_directories_and_files() {
    let root = unique_temp_dir();
    initialize_workspace(&root).unwrap();

    let paths = WorkspacePaths::new(&root);
    assert!(paths.sources_inbox.is_dir());
    assert!(paths.wiki_root.join("index.md").is_file());
    assert!(paths.config_root.join("workspace.yaml").is_file());
    assert!(
        fs::read_to_string(paths.config_root.join("AGENTS.md"))
            .unwrap()
            .contains("agent-wiki")
    );

    let _ = fs::remove_dir_all(&root);
}
