use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use agent_wiki_core::db::Database;
use agent_wiki_daemon::run_watch_loop_until;
use tempfile::tempdir;
use workspace_format::{WorkspacePaths, initialize_workspace};

#[test]
fn daemon_refreshes_sources_in_once_mode() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("workspace");
    initialize_workspace(&root).unwrap();
    let paths = WorkspacePaths::new(&root);
    std::fs::write(paths.sources_inbox.join("article.md"), "# Hello\n").unwrap();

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

    let db = Database::open_read_only(paths.state_root.join("jobs.db")).unwrap();
    let counts = db.workspace_counts().unwrap();
    assert_eq!(counts.sources, 1);
    assert_eq!(counts.jobs, 1);
    assert_eq!(counts.pending_jobs, 1);
}

#[test]
fn daemon_watch_loop_refreshes_after_a_live_source_change() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("workspace");
    initialize_workspace(&root).unwrap();
    let paths = WorkspacePaths::new(&root);

    let (tx, rx) = channel();
    let watch_root = root.clone();
    std::thread::spawn(move || {
        let result = run_watch_loop_until(watch_root, 2);
        tx.send(result).unwrap();
    });

    wait_for(
        Duration::from_secs(5),
        || paths.state_root.join("jobs.db").exists(),
        "daemon to finish its initial refresh",
    );

    std::fs::write(
        paths.sources_inbox.join("article.md"),
        "# Hello from watch\n",
    )
    .unwrap();

    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("watch loop to exit after the watched refresh");
    result.unwrap();

    let db = Database::open_read_only(paths.state_root.join("jobs.db")).unwrap();
    let counts = db.workspace_counts().unwrap();
    assert_eq!(counts.sources, 1);
    assert_eq!(counts.jobs, 1);
    assert_eq!(counts.pending_jobs, 1);
}

fn wait_for(timeout: Duration, condition: impl Fn() -> bool, message: &str) {
    let started = std::time::Instant::now();
    while started.elapsed() < timeout {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    panic!("timed out waiting for {message}");
}
