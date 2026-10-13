//! Streept Spatial Data Plane.
//!
//! This module describes the datasets that make Streept's navigation engine
//! independent of public map APIs at runtime.  Runtime services consume a
//! signed/versioned manifest and immutable regional artifacts; ingestion and
//! generation happen outside the request path.

use std::{fs, path::{Path, PathBuf}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetArtifact {
    pub id: String,
    pub kind: String,
    pub version: String,
    pub region: String,
    pub path: String,
    pub sha256: Option<String>,
    pub generated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpatialManifest {
    pub schema_version: u32,
    pub dataset_version: String,
    pub generated_at: Option<String>,
    pub artifacts: Vec<DatasetArtifact>,
}

impl SpatialManifest {
    pub fn load(path: Option<PathBuf>) -> Self {
        let Some(path) = path else { return Self::default(); };
        match fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(manifest) => manifest,
                Err(error) => {
                    tracing::warn!(path=%path.display(), %error, "invalid spatial dataset manifest");
                    Self::default()
                }
            },
            Err(error) => {
                tracing::warn!(path=%path.display(), %error, "spatial dataset manifest unavailable");
                Self::default()
            }
        }
    }

    pub fn artifact(&self, id: &str) -> Option<&DatasetArtifact> {
        self.artifacts.iter().find(|artifact| artifact.id == id)
    }

    pub fn available_artifacts(&self) -> Vec<&DatasetArtifact> {
        self.artifacts.iter().filter(|artifact| artifact_available(artifact)).collect()
    }

    pub fn is_consistent(&self) -> bool {
        !self.dataset_version.is_empty()
            && self.schema_version >= 1
            && self.artifacts.iter().all(|artifact| artifact.version == self.dataset_version)
    }
}

/// Resolve a manifest path without allowing a deployment to accidentally
/// expose arbitrary filesystem paths through the HTTP API.
pub fn manifest_path_from_env() -> Option<PathBuf> {
    std::env::var("STREEPT_SPATIAL_MANIFEST")
        .ok()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

/// Returns true when an artifact points at an existing immutable deployment
/// object. This is intentionally a shallow check; cryptographic verification
/// belongs in the release/ingestion pipeline rather than request handling.
pub fn artifact_available(artifact: &DatasetArtifact) -> bool {
    let path = Path::new(&artifact.path);
    path.is_file() || path.is_dir()
}
