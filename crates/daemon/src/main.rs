use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use anyhow::{Context, Result};
use clap::Parser;
use notify::{RecursiveMode, Watcher};
use workspace_format::WorkspacePaths;

use agent_wiki_core::refresh_workspace;

#[derive(Debug, Parser)]
#[command(name = "agent-wiki-daemon")]
struct Args {
    #[arg(long)]
    once: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let root = std::env::current_dir().context("failed to resolve workspace root")?;

    if args.once {
        run_refresh_once(&root)?;
        return Ok(());
    }

    run_watch_loop(root)
}

fn run_refresh_once(root: &PathBuf) -> Result<()> {
    let summary = refresh_workspace(root)?;
    println!(
        "daemon refresh complete: examined={}, created_sources={}, created_jobs={}",
        summary.examined, summary.created_sources, summary.created_jobs
    );
    Ok(())
}

fn run_watch_loop(root: PathBuf) -> Result<()> {
    run_refresh_once(&root)?;
    let paths = WorkspacePaths::new(&root);
    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(move |result| {
        let _ = tx.send(result);
    })?;

    watcher.watch(&paths.sources_inbox, RecursiveMode::Recursive)?;
    watcher.watch(&paths.config_root, RecursiveMode::Recursive)?;

    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(Ok(_event)) => {
                run_refresh_once(&root)?;
            }
            Ok(Err(error)) => return Err(error.into()),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    Ok(())
}
