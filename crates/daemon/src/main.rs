use agent_wiki_daemon::{run_refresh_once, run_watch_loop};
use anyhow::{Context, Result};
use clap::Parser;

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
        let summary = run_refresh_once(&root)?;
        println!(
            "daemon refresh complete: examined={}, created_sources={}, created_jobs={}",
            summary.examined, summary.created_sources, summary.created_jobs
        );
        return Ok(());
    }

    run_watch_loop(root)
}
