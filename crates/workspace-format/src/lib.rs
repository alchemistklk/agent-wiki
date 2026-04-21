use std::fs;
use std::path::{Path, PathBuf};

pub const WORKSPACE_DIR: &str = ".agent-wiki";
const AGENT_INSTRUCTIONS: &str = r#"# Agent Wiki Collaboration

Before ending any substantial task, run `agent-wiki sync status` for this project.
If sync is required, inspect all project changes since the previous checkpoint
and update `.agent-wiki/wiki` with durable facts from this session: decisions,
implemented changes, architecture notes, open questions, and next steps.
After consolidation, run `agent-wiki sync checkpoint` so the next status check
compares against the new source-of-truth state.

Do not only summarize the chat. Consolidate the necessary progress into the
designed wiki structure so `.agent-wiki/wiki` remains the source of truth.
"#;

#[derive(Debug, Clone)]
pub struct WorkspacePaths {
    pub root: PathBuf,
    pub sources_inbox: PathBuf,
    pub sources_processed: PathBuf,
    pub wiki_root: PathBuf,
    pub reviews_open: PathBuf,
    pub reviews_resolved: PathBuf,
    pub state_root: PathBuf,
    pub config_root: PathBuf,
}

impl WorkspacePaths {
    pub fn new(project_root: impl AsRef<Path>) -> Self {
        let root = resolve_workspace_root(project_root);
        Self {
            sources_inbox: root.join("sources/inbox"),
            sources_processed: root.join("sources/processed"),
            wiki_root: root.join("wiki"),
            reviews_open: root.join("reviews/open"),
            reviews_resolved: root.join("reviews/resolved"),
            state_root: root.join("state"),
            config_root: root.join("config"),
            root,
        }
    }
}

pub fn initialize_workspace(project_root: impl AsRef<Path>) -> std::io::Result<()> {
    let project_root = resolve_project_root(project_root);
    let paths = WorkspacePaths::new(&project_root);
    let wiki_topics = paths.wiki_root.join("topics");
    let wiki_entities = paths.wiki_root.join("entities");
    let wiki_sources = paths.wiki_root.join("sources");

    for dir in [
        &paths.root,
        &paths.sources_inbox,
        &paths.sources_processed,
        &paths.wiki_root,
        &wiki_topics,
        &wiki_entities,
        &wiki_sources,
        &paths.reviews_open,
        &paths.reviews_resolved,
        &paths.state_root,
        &paths.config_root,
    ] {
        fs::create_dir_all(dir)?;
    }

    write_if_missing(paths.wiki_root.join("index.md"), "# Wiki Index\n")?;
    write_if_missing(paths.wiki_root.join("log.md"), "# Change Log\n")?;
    write_if_missing(paths.config_root.join("workspace.yaml"), "version: v1\n")?;
    write_if_missing(paths.config_root.join("AGENTS.md"), AGENT_INSTRUCTIONS)?;
    write_if_missing(paths.config_root.join("CLAUDE.md"), AGENT_INSTRUCTIONS)?;
    write_if_missing(project_root.join("AGENTS.md"), AGENT_INSTRUCTIONS)?;
    write_if_missing(project_root.join("CLAUDE.md"), AGENT_INSTRUCTIONS)?;

    Ok(())
}

pub fn resolve_project_root(project_root: impl AsRef<Path>) -> PathBuf {
    let project_root = project_root.as_ref();
    if project_root
        .file_name()
        .is_some_and(|name| name == WORKSPACE_DIR)
    {
        project_root
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| project_root.to_path_buf())
    } else {
        project_root.to_path_buf()
    }
}

pub fn resolve_workspace_root(project_root: impl AsRef<Path>) -> PathBuf {
    resolve_project_root(project_root).join(WORKSPACE_DIR)
}

fn write_if_missing(path: PathBuf, contents: &str) -> std::io::Result<()> {
    if !path.exists() {
        fs::write(path, contents)?;
    }

    Ok(())
}
