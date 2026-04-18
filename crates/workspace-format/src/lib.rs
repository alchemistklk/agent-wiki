use std::fs;
use std::path::{Path, PathBuf};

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
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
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

pub fn initialize_workspace(root: impl AsRef<Path>) -> std::io::Result<()> {
    let paths = WorkspacePaths::new(root);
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
    write_if_missing(
        paths.config_root.join("AGENTS.md"),
        "Use agent-wiki workspace rules.\n",
    )?;
    write_if_missing(
        paths.config_root.join("CLAUDE.md"),
        "Use agent-wiki workspace rules.\n",
    )?;

    Ok(())
}

fn write_if_missing(path: PathBuf, contents: &str) -> std::io::Result<()> {
    if !path.exists() {
        fs::write(path, contents)?;
    }

    Ok(())
}
