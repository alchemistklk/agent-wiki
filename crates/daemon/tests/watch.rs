use std::process::{Command, Stdio};

use agent_wiki_core::db::Database;
use tempfile::tempdir;
use workspace_format::initialize_workspace;

#[test]
fn daemon_refreshes_sources_in_once_mode() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("workspace");
    initialize_workspace(&root).unwrap();
    std::fs::write(root.join("sources/inbox/article.md"), "# Hello\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_agent-wiki-daemon"))
        .arg("--once")
        .current_dir(&root)
        .stdout(Stdio::piped())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("daemon refresh complete"));
    assert!(stdout.contains("examined=1"));
    assert!(stdout.contains("created_sources=1"));
    assert!(stdout.contains("created_jobs=1"));

    let db = Database::open_read_only(root.join("state/jobs.db")).unwrap();
    let counts = db.workspace_counts().unwrap();
    assert_eq!(counts.sources, 1);
    assert_eq!(counts.jobs, 1);
    assert_eq!(counts.pending_jobs, 1);
}
