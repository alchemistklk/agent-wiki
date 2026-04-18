use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    pub version: String,
    pub request_id: String,
    pub command: String,
    pub workspace: String,
    pub payload: Value,
}

impl ProtocolRequest {
    pub fn new(command: impl Into<String>, workspace: impl Into<String>) -> Self {
        Self {
            version: ProtocolVersion::V1.as_str().to_string(),
            request_id: "generated-in-cli".to_string(),
            command: command.into(),
            workspace: workspace.into(),
            payload: Value::Object(Default::default()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolResponse {
    pub version: String,
    pub request_id: String,
    pub ok: bool,
    pub data: Option<Value>,
    pub error: Option<Value>,
}

impl ProtocolResponse {
    pub fn ok(request_id: impl Into<String>, data: Value) -> Self {
        Self {
            version: ProtocolVersion::V1.as_str().to_string(),
            request_id: request_id.into(),
            ok: true,
            data: Some(data),
            error: None,
        }
    }
}
