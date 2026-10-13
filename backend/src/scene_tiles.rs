use std::{collections::HashMap, fs, path::PathBuf, sync::Arc, time::{Duration, Instant}};

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::models::SceneContext;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneTile {
    pub id: String,
    pub center_lat: f64,
    pub center_lng: f64,
    pub radius_m: f64,
    pub scene: SceneContext,
}

/// Server-side scene storage is indexed rather than eagerly deserialized.
/// A region can therefore contain millions of tiles without forcing the
/// entire scene dataset into backend RAM at startup.
#[derive(Debug, Clone)]
pub struct SceneTileStore {
    inline: Arc<HashMap<String, SceneContext>>,
    files: Arc<HashMap<String, PathBuf>>,
    cache: Arc<RwLock<HashMap<String, (Instant, SceneContext)>>>,
}

impl SceneTileStore {
    pub fn from_env() -> Self {
        let path = std::env::var("STREEPT_SCENE_TILES_FILE").ok().map(PathBuf::from);
        Self::from_path(path)
    }

    pub fn from_path(path: Option<PathBuf>) -> Self {
        let Some(path) = path else {
            return Self { inline: Arc::new(HashMap::new()), files: Arc::new(HashMap::new()), cache: Arc::new(RwLock::new(HashMap::new())) };
        };

        let mut inline = HashMap::new();
        let mut files = HashMap::new();
        if path.is_dir() {
            let mut stack = vec![path.clone()];
            while let Some(dir) = stack.pop() {
                let entries = match fs::read_dir(&dir) {
                    Ok(entries) => entries,
                    Err(err) => { tracing::warn!(path=%dir.display(), error=%err, "scene tile shard directory unavailable"); continue; }
                };
                for entry in entries.flatten() {
                    let child = entry.path();
                    if child.is_dir() { stack.push(child); continue; }
                    if child.extension().and_then(|v| v.to_str()) != Some("json") { continue; }
                    if let Some(id) = tile_id_from_shard_path(&path, &child) {
                        files.insert(id, child);
                    }
                }
            }
        } else {
            let raw = match fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(err) => {
                    tracing::warn!(path=%path.display(), error=%err, "scene tile file unavailable");
                    return Self { inline: Arc::new(HashMap::new()), files: Arc::new(HashMap::new()), cache: Arc::new(RwLock::new(HashMap::new())) };
                }
            };
            match serde_json::from_str::<Vec<SceneTile>>(&raw) {
                Ok(parsed) => {
                    for tile in parsed {
                        if valid_tile(&tile) { inline.insert(tile.id, tile.scene); }
                    }
                }
                Err(err) => tracing::warn!(path=%path.display(), error=%err, "scene tile file invalid"),
            }
        }
        tracing::info!(inline=inline.len(), sharded=files.len(), path=%path.display(), "indexed server-side scene tiles");
        Self { inline: Arc::new(inline), files: Arc::new(files), cache: Arc::new(RwLock::new(HashMap::new())) }
    }

    pub fn get(&self, id: &str) -> Option<SceneContext> {
        self.inline.get(id).cloned()
    }

    pub async fn get_async(&self, id: &str) -> Option<SceneContext> {
        if let Some(scene) = self.inline.get(id) { return Some(scene.clone()); }
        {
            let cache = self.cache.read().await;
            if let Some((created, scene)) = cache.get(id) {
                if created.elapsed() < Duration::from_secs(300) { return Some(scene.clone()); }
            }
        }
        let path = self.files.get(id)?.clone();
        let raw = tokio::fs::read_to_string(path).await.ok()?;
        let tile = serde_json::from_str::<SceneTile>(&raw).ok()?;
        if !valid_tile(&tile) { return None; }
        let scene = tile.scene;
        let mut cache = self.cache.write().await;
        cache.insert(id.to_string(), (Instant::now(), scene.clone()));
        if cache.len() > 2048 {
            if let Some(oldest) = cache.iter().min_by_key(|(_, value)| value.0).map(|(key, _)| key.clone()) { cache.remove(&oldest); }
        }
        Some(scene)
    }

    pub fn is_empty(&self) -> bool { self.inline.is_empty() && self.files.is_empty() }
    pub fn shard_count(&self) -> usize { self.files.len() }
}

fn valid_tile(tile: &SceneTile) -> bool {
    !tile.id.is_empty() && tile.center_lat.is_finite() && tile.center_lng.is_finite() && tile.radius_m.is_finite() && tile.radius_m > 0.0
}

fn tile_id_from_shard_path(root: &PathBuf, file: &PathBuf) -> Option<String> {
    let relative = file.strip_prefix(root).ok()?;
    let mut parts = relative.iter().map(|v| v.to_str()).collect::<Option<Vec<_>>>()?;
    if parts.len() != 3 || !parts[2].ends_with(".json") { return None; }
    parts[2] = parts[2].trim_end_matches(".json");
    if parts.iter().any(|part| part.is_empty()) { return None; }
    Some(format!("{}/{}/{}", parts[0], parts[1], parts[2]))
}

pub fn tile_id(lat: f64, lng: f64, zoom: u8) -> Option<String> {
    if !lat.is_finite() || !lng.is_finite() || lat.abs() > 90.0 || lng.abs() > 180.0 || zoom > 22 { return None; }
    let n = 2_f64.powi(i32::from(zoom));
    let x = ((lng + 180.0) / 360.0 * n).floor().clamp(0.0, n - 1.0) as u32;
    let lat_rad = lat.to_radians();
    let y_float = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / std::f64::consts::PI) / 2.0 * n;
    let y = y_float.floor().clamp(0.0, n - 1.0) as u32;
    Some(format!("{}/{}/{}", zoom, x, y))
}
