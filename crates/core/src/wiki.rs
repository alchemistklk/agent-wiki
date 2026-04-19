use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatchChange {
    pub path: String,
    pub operation: String,
    pub expected_hash: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatchRequest {
    pub job_id: String,
    pub allowed_paths: Vec<String>,
    pub changes: Vec<PatchChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadContextRequest {
    pub job_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadContextFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadContextResponse {
    pub job_id: String,
    pub summary: String,
    pub files: Vec<ReadContextFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApplyPatchResponse {
    pub job_id: String,
    pub validated: bool,
}

pub fn validate_patch_paths(request: &PatchRequest) -> Result<()> {
    for change in &request.changes {
        if !request.allowed_paths.iter().any(|path| path == &change.path) {
            return Err(anyhow!(
                "path {} is not allowed for job {}",
                change.path,
                request.job_id
            ));
        }
    }

    Ok(())
}

pub fn apply_patch(request: &PatchRequest) -> Result<()> {
    validate_patch_paths(request)
}
