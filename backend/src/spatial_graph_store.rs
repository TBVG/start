//! Lazy on-disk spatial graph tile store.
//!
//! Graph artifacts are generated as z/x/y shards. The backend indexes paths at
//! startup but deserializes only the tile requested by a navigation session.
//! This keeps a regional/country graph out of process RAM.

use std::{collections::HashMap, fs, path::{Path, PathBuf}, sync::Arc, time::{Duration, Instant}};
use tokio::sync::RwLock;

use crate::spatial_graph::SpatialGraphContext;
use crate::scene_tiles::tile_id;

#[derive(Debug, Clone)]
pub struct SpatialGraphStore {
    files: Arc<HashMap<String, PathBuf>>,
    cache: Arc<RwLock<HashMap<String, (Instant, SpatialGraphContext)>>>,
}

impl SpatialGraphStore {
    pub fn from_env() -> Self {
        let path = std::env::var("STREEPT_SPATIAL_GRAPH_TILES").ok().map(PathBuf::from);
        Self::from_path(path)
    }

    pub fn from_path(path: Option<PathBuf>) -> Self {
        let mut files = HashMap::new();
        if let Some(root) = path.filter(|p| p.is_dir()) {
            let mut stack = vec![root.clone()];
            while let Some(dir) = stack.pop() {
                let Ok(entries) = fs::read_dir(&dir) else { continue };
                for entry in entries.flatten() {
                    let child = entry.path();
                    if child.is_dir() { stack.push(child); continue; }
                    if child.extension().and_then(|v| v.to_str()) != Some("json") { continue; }
                    if let Some(id) = tile_id_from_path(&root, &child) { files.insert(id, child); }
                }
            }
            tracing::info!(graph_tiles=files.len(), path=%root.display(), "indexed spatial graph tiles");
        }
        Self { files: Arc::new(files), cache: Arc::new(RwLock::new(HashMap::new())) }
    }

    pub async fn get(&self, lat: f64, lng: f64, zoom: u8) -> Option<SpatialGraphContext> {
        let id = tile_id(lat, lng, zoom)?;
        {
            let cache = self.cache.read().await;
            if let Some((created, graph)) = cache.get(&id) {
                if created.elapsed() < Duration::from_secs(300) { return Some(graph.clone()); }
            }
        }
        let path = self.files.get(&id)?.clone();
        let raw = tokio::fs::read_to_string(path).await.ok()?;
        let graph = serde_json::from_str::<SpatialGraphContext>(&raw).ok()?;
        let mut cache = self.cache.write().await;
        cache.insert(id.clone(), (Instant::now(), graph.clone()));
        if cache.len() > 512 {
            if let Some(oldest) = cache.iter().min_by_key(|(_, value)| value.0).map(|(key, _)| key.clone()) { cache.remove(&oldest); }
        }
        Some(graph)
    }

    pub fn tile_count(&self) -> usize { self.files.len() }
    pub fn is_empty(&self) -> bool { self.files.is_empty() }
}

fn tile_id_from_path(root: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(root).ok()?;
    let mut parts = relative.iter().map(|v| v.to_str()).collect::<Option<Vec<_>>>()?;
    if parts.len() != 3 || !parts[2].ends_with(".json") { return None; }
    parts[2] = parts[2].trim_end_matches(".json");
    if parts.iter().any(|part| part.is_empty()) { return None; }
    Some(format!("{}/{}/{}", parts[0], parts[1], parts[2]))
}
