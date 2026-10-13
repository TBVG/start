# Streept Production Platform Pass 175

This pass moves Streept from a feature-heavy prototype toward a controlled production platform.

## Delivered

- Added an explicit backend provider boundary for external geospatial services.
- Made routing provider selection primary-first with optional fallback and de-duplicated endpoints.
- Added production environment validation for JWT secrets and CORS configuration.
- Made runtime Overpass scene generation an explicit development fallback; production can require pre-generated Streept scene tiles.
- Moved geocoder provider configuration behind `GEOCODER_URL` instead of hard-coding it in the handler.
- Removed browser-direct OSRM and Photon fallbacks so routing/geocoding remain backend-controlled.
- Made base map and label tile providers configurable at build time.
- Added production environment template and CI quality gates for frontend/backend release hygiene.
- Extended backend metrics with navigation-session and scene-data readiness signals.
- Added a production CSP at the nginx boundary while preserving the Cesium/Leaflet rendering stack.

## Product direction

Streept's long-term moat remains the Spatial Intelligence Core: Rust owns route tracking, lane/junction reasoning, hazard policy, route choice, predictive spatial memory and driver-facing decisions. External providers are replaceable inputs, not product logic.

## Production data boundary

The intended production path is:

`OSM/provider ingestion -> Streept spatial data -> scene tiles/routing data -> backend -> Rust Navigation Core -> client rendering`

Public Overpass/Photon/OSRM services remain development/default providers only. Production deployments should replace them with controlled regional infrastructure as coverage grows.

## Privacy direction

The browser no longer needs to contact routing/geocoding providers directly. This keeps provider traffic centralized and makes future privacy-preserving routing/geocoding, regional data residency, and provider replacement possible without shipping provider-specific logic to every client.

## Follow-on foundation included with this release

Alpha 176 scaffolding is included for self-hosted regional OSRM builds and the controlled Spatial Data Plane. The actual regional PostGIS/scene extraction implementation is the next coding block; it should be built before production traffic scale rather than treating Overpass as permanent infrastructure.
