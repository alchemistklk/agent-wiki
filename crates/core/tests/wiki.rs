use agent_wiki_core::{
    protocol::ProtocolResponse,
    wiki::{
        ApplyPatchResponse, PatchAuthorization, PatchChange, PatchRequest, ReadContextFile,
        ReadContextRequest, ReadContextResponse, apply_patch, validate_patch_request,
    },
};

#[test]
fn patch_validation_rejects_paths_outside_the_allowed_list() {
    let request = PatchRequest {
        job_id: "job_1".into(),
        changes: vec![PatchChange {
            path: "wiki/other.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:abc".into(),
            content: "content".into(),
        }],
    };
    let authorization = PatchAuthorization::new(
        ["wiki/topics/llm.md"],
        [("wiki/topics/llm.md", "sha256:abc")],
    );

    let error = validate_patch_request(&request, &authorization).unwrap_err();
    assert!(error.to_string().contains("not allowed"));
}

#[test]
fn patch_validation_rejects_parent_directory_escape_even_if_trusted_input_exists() {
    let request = PatchRequest {
        job_id: "job_escape".into(),
        changes: vec![PatchChange {
            path: "../wiki/topics/llm.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:abc".into(),
            content: "content".into(),
        }],
    };
    let authorization = PatchAuthorization::new(
        ["wiki/topics/llm.md"],
        [("wiki/topics/llm.md", "sha256:abc")],
    );

    let error = validate_patch_request(&request, &authorization).unwrap_err();
    assert!(error.to_string().contains("must stay within wiki/"));
}

#[test]
fn apply_patch_rejects_hash_mismatch_against_trusted_authorization() {
    let request = PatchRequest {
        job_id: "job_hash".into(),
        changes: vec![PatchChange {
            path: "wiki/topics/llm.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:attacker".into(),
            content: "content".into(),
        }],
    };
    let authorization = PatchAuthorization::new(
        ["wiki/topics/llm.md"],
        [("wiki/topics/llm.md", "sha256:trusted")],
    );

    let error = apply_patch(&request, &authorization).unwrap_err();
    assert!(error.to_string().contains("hash mismatch"));
}

#[test]
fn wiki_read_context_request_and_response_round_trip_through_the_protocol_envelope() {
    let request = ReadContextRequest {
        job_id: "job_1".into(),
    };

    let protocol_request =
        agent_wiki_core::protocol::ProtocolRequest::wiki_read_context("/tmp/wiki", request);
    let request_json = serde_json::to_value(&protocol_request).unwrap();
    assert_eq!(request_json["command"], "wiki.read_context");
    assert_eq!(request_json["payload"]["job_id"], "job_1");

    let response = ReadContextResponse {
        job_id: "job_1".into(),
        summary: "curated context".into(),
        files: vec![ReadContextFile {
            path: "wiki/topics/llm.md".into(),
            content: "# topic".into(),
        }],
    };
    let protocol_response = ProtocolResponse::ok_typed("req_1", &response);
    let response_json = serde_json::to_value(&protocol_response).unwrap();
    assert_eq!(response_json["ok"], true);
    assert_eq!(response_json["data"]["summary"], "curated context");
    assert_eq!(
        response_json["data"]["files"][0]["path"],
        "wiki/topics/llm.md"
    );
}

#[test]
fn wiki_apply_patch_request_and_response_round_trip_through_the_protocol_envelope() {
    let request = PatchRequest {
        job_id: "job_2".into(),
        changes: vec![PatchChange {
            path: "wiki/topics/llm.md".into(),
            operation: "replace".into(),
            expected_hash: "sha256:abc".into(),
            content: "content".into(),
        }],
    };

    let protocol_request =
        agent_wiki_core::protocol::ProtocolRequest::wiki_apply_patch("/tmp/wiki", request);
    let request_json = serde_json::to_value(&protocol_request).unwrap();
    assert_eq!(request_json["command"], "wiki.apply_patch");
    assert_eq!(
        request_json["payload"]["changes"][0]["path"],
        "wiki/topics/llm.md"
    );

    let response = ApplyPatchResponse {
        job_id: "job_2".into(),
        validated: true,
    };
    let protocol_response = ProtocolResponse::ok_typed("req_2", &response);
    let response_json = serde_json::to_value(&protocol_response).unwrap();
    assert_eq!(response_json["data"]["job_id"], "job_2");
    assert_eq!(response_json["data"]["validated"], true);
}
