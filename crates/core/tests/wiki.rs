use agent_wiki_core::wiki::{PatchChange, PatchRequest, validate_patch_paths};

#[test]
fn patch_validation_rejects_paths_outside_the_allowed_list() {
    let request = PatchRequest {
        job_id: "job_1".into(),
        allowed_paths: vec!["wiki/topics/llm.md".into()],
        changes: vec![PatchChange {
            path: "wiki/other.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:abc".into(),
            content: "content".into(),
        }],
    };

    let error = validate_patch_paths(&request).unwrap_err();
    assert!(error.to_string().contains("not allowed"));
}
