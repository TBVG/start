use std::env;
use uuid::Uuid;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub osrm_url: String,
    pub routing_fallback_url: Option<String>,
    pub traffic_refresh_seconds: u64,
    pub cors_origin: String,
    pub route_cache_ttl_seconds: u64,
    pub vehicle_ingest_token: Option<String>,
    pub environment: String,
    pub remote_scene_fallback: bool,
    pub geocoder_url: String,
    pub map_tile_url: String,
    pub map_label_tile_url: Option<String>,
    pub imagery_tile_url: String,
    pub metrics_token: Option<String>,
    pub max_request_body_bytes: usize,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let environment = env::var("STREEPT_ENV").unwrap_or_else(|_| "development".to_string());
        let remote_scene_fallback = env::var("STREEPT_REMOTE_SCENE_FALLBACK")
            .ok()
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
            .unwrap_or(environment != "production");
        let geocoder_url = env::var("GEOCODER_URL").unwrap_or_else(|_| "https://photon.komoot.io/api".to_string());
        let map_tile_url = env::var("MAP_TILE_URL").unwrap_or_else(|_| "https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Dark_Gray_Base/MapServer/tile/{z}/{y}/{x}".to_string());
        let map_label_tile_url = env::var("MAP_LABEL_TILE_URL").ok().filter(|v| !v.trim().is_empty());
        let imagery_tile_url = env::var("IMAGERY_TILE_URL").unwrap_or_else(|_| "https://services.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}".to_string());
        let metrics_token = env::var("METRICS_TOKEN").ok().filter(|v| v.trim().len() >= 24);
        let max_request_body_bytes = env::var("MAX_REQUEST_BODY_BYTES").ok().and_then(|v| v.parse().ok()).unwrap_or(512 * 1024);
        if environment == "production" && !remote_scene_fallback {
            tracing::info!("production mode: runtime Overpass scene fallback disabled");
        }
        Ok(Config {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/navigation_app".to_string()),
            // Never ship a known JWT signing secret. If one is not supplied,
            // generate a per-process secret; this keeps local development keyless
            // while making token forgery impossible from a published default.
            // Operators should set JWT_SECRET in any deployment that needs
            // sessions to survive a backend restart.
            jwt_secret: env::var("JWT_SECRET")
                .ok()
                .filter(|value| value.len() >= 32)
                .unwrap_or_else(|| Uuid::new_v4().to_string() + &Uuid::new_v4().to_string()),
            osrm_url: env::var("OSRM_URL")
                .or_else(|_| env::var("ROUTING_URL"))
                .unwrap_or_else(|_| "https://router.project-osrm.org".to_string()),
            // A second OSRM-compatible public endpoint prevents one provider outage or
            // rate-limit from making every trip fail. Deployments can override it
            // with a managed/self-hosted endpoint, or set an explicitly empty
            // ROUTING_FALLBACK_URL only by changing this default in their config.
            routing_fallback_url: Some(
                env::var("ROUTING_FALLBACK_URL")
                    .ok()
                    .filter(|v| !v.trim().is_empty())
                    .unwrap_or_else(|| "https://routing.openstreetmap.de/routed-car".to_string()),
            ),
            traffic_refresh_seconds: env::var("TRAFFIC_REFRESH_SECONDS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(30),
            cors_origin: env::var("CORS_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:3000".to_string()),
            route_cache_ttl_seconds: env::var("ROUTE_CACHE_TTL_SECONDS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(30),
            vehicle_ingest_token: env::var("VEHICLE_INGEST_TOKEN").ok().filter(|v| !v.trim().is_empty()),
            environment,
            remote_scene_fallback,
            geocoder_url,
            map_tile_url,
            map_label_tile_url,
            imagery_tile_url,
            metrics_token,
            max_request_body_bytes,
        })
    }

    pub fn validate_for_runtime(&self) -> anyhow::Result<()> {
        if self.environment == "production" {
            let configured_secret = env::var("JWT_SECRET").ok().filter(|value| value.len() >= 32);
            if configured_secret.is_none() {
                anyhow::bail!("JWT_SECRET must be explicitly configured with at least 32 characters in production");
            }
            if !self.cors_origin.trim_start().starts_with("https://") {
                anyhow::bail!("CORS_ORIGIN must be an explicit HTTPS origin in production");
            }
            if !self.remote_scene_fallback && self.osrm_url.trim().is_empty() {
                anyhow::bail!("A routing provider is required in production");
            }
        }
        Ok(())
    }

    /// A fixed, deterministic config for tests — doesn't touch env vars or
    /// database_url (tests get their pool directly from #[sqlx::test], not
    /// through this config). Not cfg-gated: integration tests in `tests/`
    /// compile this crate as a normal (non-`cfg(test)`) dependency, so a
    /// `#[cfg(test)]` guard here wouldn't actually be visible to them.
    pub fn for_test() -> Self {
        Config {
            database_url: String::new(),
            jwt_secret: "test-secret-do-not-use-in-production".to_string(),
            osrm_url: "http://localhost:5000".to_string(),
            routing_fallback_url: None,
            traffic_refresh_seconds: 30,
            cors_origin: "http://localhost:3000".to_string(),
            route_cache_ttl_seconds: 1,
            vehicle_ingest_token: Some("test-vehicle-token".to_string()),
            environment: "test".to_string(),
            remote_scene_fallback: true,
            geocoder_url: "http://localhost:8080/api".to_string(),
            map_tile_url: "http://localhost:3000/api/map-tile/{z}/{x}/{y}".to_string(),
            map_label_tile_url: None,
            imagery_tile_url: "http://localhost:3000/api/imagery-tile/{z}/{x}/{y}".to_string(),
            metrics_token: Some("test-metrics-token-01234567890123456789".to_string()),
            max_request_body_bytes: 512 * 1024,
        }
    }
}

