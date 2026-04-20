use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use workspace_format::{WorkspacePaths, initialize_workspace};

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

#[test]
fn initialize_workspace_preserves_existing_files_on_rerun() {
    let root = unique_temp_dir();
    initialize_workspace(&root).unwrap();

    let paths = WorkspacePaths::new(&root);
    let index_path = paths.wiki_root.join("index.md");
    let log_path = paths.wiki_root.join("log.md");
    let workspace_config_path = paths.config_root.join("workspace.yaml");
    let agents_path = paths.config_root.join("AGENTS.md");
    let claude_path = paths.config_root.join("CLAUDE.md");

    fs::write(&index_path, "custom index\n").unwrap();
    fs::write(&log_path, "custom log\n").unwrap();
    fs::write(&workspace_config_path, "version: custom\n").unwrap();
    fs::write(&agents_path, "custom agents\n").unwrap();
    fs::write(&claude_path, "custom claude\n").unwrap();

    initialize_workspace(&root).unwrap();

    assert_eq!(fs::read_to_string(index_path).unwrap(), "custom index\n");
    assert_eq!(fs::read_to_string(log_path).unwrap(), "custom log\n");
    assert_eq!(
        fs::read_to_string(workspace_config_path).unwrap(),
        "version: custom\n"
    );
    assert_eq!(fs::read_to_string(agents_path).unwrap(), "custom agents\n");
    assert_eq!(fs::read_to_string(claude_path).unwrap(), "custom claude\n");

    let _ = fs::remove_dir_all(&root);
}
