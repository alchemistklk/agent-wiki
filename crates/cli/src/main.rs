use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use agent_wiki_core::{
    db::{Database, WorkspaceCounts},
    jobs, sources, sync,
};
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand, error::ErrorKind};
use serde_json::{Value, json};
use workspace_format::{WorkspacePaths, initialize_workspace};

#[derive(Debug, Parser)]
#[command(name = "agent-wiki")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommands,
    },
    Sources {
        #[command(subcommand)]
        command: SourcesCommands,
    },
    Jobs {
        #[command(subcommand)]
        command: JobsCommands,
    },
    Sync {
        #[command(subcommand)]
        command: SyncCommands,
    },
}

#[derive(Debug, Subcommand)]
enum WorkspaceCommands {
    Init {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Status {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SourcesCommands {
    Scan {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum JobsCommands {
    Next {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SyncCommands {
    Status {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Checkpoint {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    let request_id = request_id_token();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) {
                error.print().expect("clap help/version prints");
                std::process::exit(0);
            }
            let envelope = error_envelope(&request_id, &error.to_string());
            println!(
                "{}",
                serde_json::to_string(&envelope).expect("error envelope serializes")
            );
            std::process::exit(1);
        }
    };

    if let Err(error) = run(cli, &request_id) {
        let envelope = error_envelope(&request_id, &error);
        println!(
            "{}",
            serde_json::to_string(&envelope).expect("error envelope serializes")
        );
        std::process::exit(1);
    }
}

fn run(cli: Cli, request_id: &str) -> Result<()> {
    let envelope = match cli.command {
        Commands::Workspace { command } => match command {
            WorkspaceCommands::Init { path, json } => {
                let _ = json;
                workspace_init(request_id, &path)?
            }
            WorkspaceCommands::Status { path, json } => {
                let _ = json;
                workspace_status(request_id, &path)?
            }
        },
        Commands::Sources { command } => match command {
            SourcesCommands::Scan { path, json } => {
                let _ = json;
                sources_scan(request_id, &path)?
            }
        },
        Commands::Jobs { command } => match command {
            JobsCommands::Next { path, json } => {
                let _ = json;
                jobs_next(request_id, &path)?
            }
        },
        Commands::Sync { command } => match command {
            SyncCommands::Status { path, json } => {
                let _ = json;
                sync_status(request_id, &path)?
            }
            SyncCommands::Checkpoint { path, json } => {
                let _ = json;
                sync_checkpoint(request_id, &path)?
            }
        },
    };

    println!("{}", serde_json::to_string(&envelope)?);
    Ok(())
}

fn workspace_init(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    initialize_workspace(&root)?;
    let paths = WorkspacePaths::new(root);
    Ok(success_envelope(
        request_id,
        json!({
            "workspace": workspace_descriptor(&paths),
        }),
    ))
}

fn workspace_status(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    let paths = WorkspacePaths::new(root);
    let db_path = database_path(&paths);
    let counts = if db_path.exists() {
        Database::open_read_only(&db_path)?.workspace_counts()?
    } else {
        WorkspaceCounts::default()
    };

    Ok(success_envelope(
        request_id,
        json!({
            "workspace": {
                "root": paths.root,
                "exists": paths.root.is_dir(),
                "directories": directory_map(&paths),
                "database": {
                    "path": db_path,
                    "exists": db_path.exists(),
                },
            },
            "counts": {
                "sources": counts.sources,
                "jobs": counts.jobs,
                "pending_jobs": counts.pending_jobs,
                "reviews": counts.reviews,
            }
        }),
    ))
}

fn sources_scan(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    let paths = WorkspacePaths::new(root);
    ensure!(
        paths.sources_inbox.is_dir(),
        "workspace is not initialized: missing .agent-wiki/sources/inbox"
    );
    fs::create_dir_all(&paths.state_root)?;
    let mut db = Database::open(database_path(&paths))?;
    let scan = sources::scan_sources(&mut db, &paths.sources_inbox)?;

    Ok(success_envelope(
        request_id,
        json!({
            "workspace": workspace_descriptor(&paths),
            "scan": {
                "examined": scan.examined,
                "created_sources": scan.created_sources,
                "created_jobs": scan.created_jobs,
            }
        }),
    ))
}

fn jobs_next(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    let paths = WorkspacePaths::new(root);
    let db_path = database_path(&paths);
    let job = if db_path.exists() {
        Some(Database::open_read_only(&db_path)?.next_pending_job()?)
    } else {
        None
    }
    .flatten();

    Ok(success_envelope(
        request_id,
        json!({
            "workspace": workspace_descriptor(&paths),
            "job": job.map(job_descriptor),
        }),
    ))
}

fn sync_status(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    let paths = WorkspacePaths::new(&root);
    let status = sync::sync_status(root)?;

    Ok(success_envelope(
        request_id,
        json!({
            "workspace": {
                "root": paths.root,
            },
            "sync": {
                "needs_sync": status.needs_sync,
                "reason": status.reason,
                "checkpoint_exists": status.checkpoint_exists,
                "checkpoint_path": status.checkpoint_path,
                "changed_files": status.changed_files,
                "instructions": status.instructions,
            }
        }),
    ))
}

fn sync_checkpoint(request_id: &str, root: impl AsRef<Path>) -> Result<Value> {
    let paths = WorkspacePaths::new(&root);
    let checkpoint = sync::sync_checkpoint(root)?;

    Ok(success_envelope(
        request_id,
        json!({
            "workspace": {
                "root": paths.root,
            },
            "sync": {
                "version": checkpoint.version,
                "checkpoint_path": checkpoint.checkpoint_path,
                "synced_at": checkpoint.synced_at,
                "tracked_files": checkpoint.tracked_files,
                "ignored_directories": checkpoint.ignored_directories,
            }
        }),
    ))
}

fn workspace_descriptor(paths: &WorkspacePaths) -> Value {
    json!({
        "root": paths.root,
        "exists": paths.root.is_dir(),
        "directories": directory_map(paths),
        "database": {
            "path": database_path(paths),
            "exists": database_path(paths).exists(),
        },
    })
}

fn directory_map(paths: &WorkspacePaths) -> Value {
    json!({
        "sources_inbox": paths.sources_inbox.is_dir(),
        "sources_processed": paths.sources_processed.is_dir(),
        "wiki_root": paths.wiki_root.is_dir(),
        "reviews_open": paths.reviews_open.is_dir(),
        "reviews_resolved": paths.reviews_resolved.is_dir(),
        "state_root": paths.state_root.is_dir(),
        "config_root": paths.config_root.is_dir(),
    })
}

fn database_path(paths: &WorkspacePaths) -> PathBuf {
    paths.state_root.join("jobs.db")
}

fn job_descriptor(job: jobs::JobRecord) -> Value {
    json!({
        "id": job.id,
        "kind": job.kind,
        "status": job.status,
        "queue_key": job.queue_key,
        "created_at": job.created_at,
        "payload": job.payload_value(),
    })
}

fn success_envelope(request_id: &str, data: Value) -> Value {
    json!({
        "version": "v1",
        "request_id": request_id,
        "ok": true,
        "data": data,
        "error": null
    })
}

fn error_envelope(request_id: &str, error: impl std::fmt::Display) -> Value {
    json!({
        "version": "v1",
        "request_id": request_id,
        "ok": false,
        "data": null,
        "error": {
            "code": "CLI_ERROR",
            "message": error.to_string(),
            "details": {}
        }
    })
}

fn request_id_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("cli-{nanos:020}")
}
