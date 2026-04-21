use workspace_format::{WorkspacePaths, resolve_project_root};

#[test]
fn workspace_paths_are_stable() {
    let paths = WorkspacePaths::new("/tmp/agent-wiki");
    assert!(paths.root.ends_with("agent-wiki/.agent-wiki"));
    assert!(paths.sources_inbox.ends_with(".agent-wiki/sources/inbox"));
    assert!(paths.wiki_root.ends_with(".agent-wiki/wiki"));
}

#[test]
fn explicit_hidden_workspace_path_is_not_nested() {
    let paths = WorkspacePaths::new("/tmp/agent-wiki/.agent-wiki");
    assert!(paths.root.ends_with("agent-wiki/.agent-wiki"));
    assert!(paths.sources_inbox.ends_with(".agent-wiki/sources/inbox"));
}

#[test]
fn project_root_resolves_from_explicit_hidden_workspace_path() {
    let root = resolve_project_root("/tmp/agent-wiki/.agent-wiki");
    assert!(root.ends_with("agent-wiki"));
}
