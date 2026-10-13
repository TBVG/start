//! Provider boundary for external geospatial services.
//!
//! Streept's navigation logic must not know whether routing/geocoding comes
//! from a public service, a self-hosted regional cluster, or a future
//! first-party service. Provider selection therefore lives at the backend edge.

/// Returns primary-first provider endpoints without duplicating provider
/// selection logic across handlers. Duplicate URLs are removed so a degraded
/// deployment never performs the same request twice under two aliases.
pub fn ordered_endpoints(primary: &str, fallback: Option<&str>) -> Vec<String> {
    let mut endpoints = Vec::with_capacity(2);
    let primary = primary.trim_end_matches('/');
    if !primary.is_empty() {
        endpoints.push(primary.to_string());
    }
    if let Some(fallback) = fallback.map(str::trim).filter(|value| !value.is_empty()) {
        let fallback = fallback.trim_end_matches('/');
        if !endpoints.iter().any(|value| value == fallback) {
            endpoints.push(fallback.to_string());
        }
    }
    endpoints
}


#[cfg(test)]
mod tests {
    use super::ordered_endpoints;

    #[test]
    fn keeps_primary_before_distinct_fallback() {
        assert_eq!(
            ordered_endpoints("https://primary.example/", Some("https://backup.example/")),
            vec!["https://primary.example".to_string(), "https://backup.example".to_string()]
        );
    }

    #[test]
    fn removes_duplicate_fallback() {
        assert_eq!(
            ordered_endpoints("https://router.example/", Some("https://router.example")),
            vec!["https://router.example".to_string()]
        );
    }

    #[test]
    fn ignores_blank_endpoints() {
        assert!(ordered_endpoints("  ", Some("  ")).is_empty());
    }

    #[test]
    fn keeps_osrm_compatible_roots_clean_for_route_path_joining() {
        assert_eq!(
            ordered_endpoints("https://router.project-osrm.org///", Some("https://routing.openstreetmap.de/routed-car/")),
            vec![
                "https://router.project-osrm.org".to_string(),
                "https://routing.openstreetmap.de/routed-car".to_string()
            ]
        );
    }
}
