use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolVersion {
    V1,
}

impl ProtocolVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V1 => "v1",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolRequest {
    pub version: ProtocolVersion,
    pub request_id: String,
    pub command: String,
    pub workspace: String,
    pub payload: Value,
}

impl ProtocolRequest {
    pub fn new(command: impl Into<String>, workspace: impl Into<String>) -> Self {
        Self {
            version: ProtocolVersion::V1,
            request_id: Uuid::new_v4().to_string(),
            command: command.into(),
            workspace: workspace.into(),
            payload: Value::Object(Default::default()),
        }
    }

    pub fn with_payload(
        command: impl Into<String>,
        workspace: impl Into<String>,
        payload: impl Serialize,
    ) -> Self {
        Self {
            payload: serde_json::to_value(payload).expect("payload serializes"),
            ..Self::new(command, workspace)
        }
    }

    pub fn wiki_read_context(
        workspace: impl Into<String>,
        request: crate::wiki::ReadContextRequest,
    ) -> Self {
        Self::with_payload("wiki.read_context", workspace, request)
    }

    pub fn wiki_apply_patch(
        workspace: impl Into<String>,
        request: crate::wiki::PatchRequest,
    ) -> Self {
        Self::with_payload("wiki.apply_patch", workspace, request)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolResponse {
    pub version: ProtocolVersion,
    pub request_id: String,
    pub ok: bool,
    pub data: Option<Value>,
    pub error: Option<Value>,
}

impl ProtocolResponse {
    pub fn ok(request_id: impl Into<String>, data: Value) -> Self {
        Self::ok_value(request_id, data)
    }

    pub fn ok_value(request_id: impl Into<String>, data: Value) -> Self {
        Self {
            version: ProtocolVersion::V1,
            request_id: request_id.into(),
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn ok_typed<T: Serialize>(request_id: impl Into<String>, data: &T) -> Self {
        Self::ok_value(
            request_id,
            serde_json::to_value(data).expect("response serializes"),
        )
    }
}
