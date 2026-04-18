use agent_wiki_core::protocol::{ProtocolRequest, ProtocolVersion};

#[test]
fn protocol_request_serializes_with_v1_envelope() {
    let request = ProtocolRequest::new("jobs.next", "/tmp/wiki");
    let json = serde_json::to_string(&request).unwrap();

    assert_eq!(ProtocolVersion::V1.as_str(), "v1");
    assert!(json.contains("\"version\":\"v1\""));
    assert!(json.contains("\"command\":\"jobs.next\""));
}

#[test]
fn protocol_request_generates_unique_request_ids() {
    let first = ProtocolRequest::new("jobs.next", "/tmp/wiki");
    let second = ProtocolRequest::new("jobs.next", "/tmp/wiki");

    assert_ne!(first.request_id, second.request_id);
}

#[test]
fn protocol_rejects_unsupported_versions_during_deserialize() {
    let request = serde_json::json!({
        "version": "v9",
        "request_id": "abc",
        "command": "jobs.next",
        "workspace": "/tmp/wiki",
        "payload": {}
    });

    let error = serde_json::from_value::<ProtocolRequest>(request).unwrap_err();

    assert!(error.to_string().contains("unknown variant"));
}
