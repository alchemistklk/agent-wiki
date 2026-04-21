use anyhow::{Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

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
    pub changes: Vec<PatchChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchAuthorization {
    allowed_paths: BTreeSet<String>,
    expected_hashes: BTreeMap<String, String>,
}

impl PatchAuthorization {
    pub fn new<P, H, PI, HI>(allowed_paths: PI, expected_hashes: HI) -> Self
    where
        PI: IntoIterator<Item = P>,
        P: Into<String>,
        HI: IntoIterator<Item = (H, H)>,
        H: Into<String>,
    {
        Self {
            allowed_paths: allowed_paths.into_iter().map(Into::into).collect(),
            expected_hashes: expected_hashes
                .into_iter()
                .map(|(path, hash)| (path.into(), hash.into()))
                .collect(),
        }
    }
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

pub fn validate_patch_request(
    request: &PatchRequest,
    authorization: &PatchAuthorization,
) -> Result<()> {
    for change in &request.changes {
        let normalized_path = normalize_wiki_path(&change.path)?;
        ensure!(
            authorization.allowed_paths.contains(&normalized_path),
            "path {} is not allowed for job {}",
            change.path,
            request.job_id
        );

        let trusted_hash = authorization
            .expected_hashes
            .get(&normalized_path)
            .ok_or_else(|| {
                anyhow!(
                    "missing trusted expected hash for path {} in job {}",
                    normalized_path,
                    request.job_id
                )
            })?;

        ensure!(
            trusted_hash == &change.expected_hash,
            "hash mismatch for path {} in job {}",
            normalized_path,
            request.job_id
        );
    }

    Ok(())
}

pub fn apply_patch(
    request: &PatchRequest,
    authorization: &PatchAuthorization,
) -> Result<ApplyPatchResponse> {
    validate_patch_request(request, authorization)?;
    Ok(ApplyPatchResponse {
        job_id: request.job_id.clone(),
        validated: true,
    })
}

fn normalize_wiki_path(path: &str) -> Result<String> {
    let mut components = Vec::new();

    for component in Path::new(path).components() {
        match component {
            Component::Normal(segment) => components.push(segment.to_string_lossy().into_owned()),
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err(anyhow!("patch path {path} must stay within wiki/"));
            }
        }
    }

    ensure!(
        !components.is_empty(),
        "patch path {path} must stay within wiki/"
    );
    ensure!(
        components.first().is_some_and(|segment| segment == "wiki"),
        "patch path {path} must stay within wiki/"
    );

    Ok(components.join("/"))
}
