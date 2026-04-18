use agent_wiki_core::protocol::{ProtocolRequest, ProtocolVersion};

#[test]
fn protocol_request_serializes_with_v1_envelope() {
    let request = ProtocolRequest::new("jobs.next", "/tmp/wiki");
    let json = serde_json::to_string(&request).unwrap();

    assert_eq!(ProtocolVersion::V1.as_str(), "v1");
    assert!(json.contains("\"version\":\"v1\""));
    assert!(json.contains("\"command\":\"jobs.next\""));
}
