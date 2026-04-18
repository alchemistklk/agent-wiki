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
