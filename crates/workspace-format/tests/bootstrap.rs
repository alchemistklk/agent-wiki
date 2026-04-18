use workspace_format::WorkspacePaths;

#[test]
fn workspace_paths_are_stable() {
    let paths = WorkspacePaths::new("/tmp/agent-wiki");
    assert!(paths.root.ends_with("agent-wiki"));
    assert!(paths.sources_inbox.ends_with("sources/inbox"));
    assert!(paths.wiki_root.ends_with("wiki"));
}
