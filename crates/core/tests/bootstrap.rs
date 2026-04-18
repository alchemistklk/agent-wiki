use agent_wiki_core::protocol::ProtocolVersion;

#[test]
fn protocol_defaults_to_v1() {
    assert_eq!(ProtocolVersion::V1.as_str(), "v1");
}
