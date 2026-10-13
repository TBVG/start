# Streept Alpha 176 — Spatial Data Plane

## Implemented

- Added a versioned `SpatialManifest` runtime contract.
- Added `GET /spatial/manifest`.
- Added deterministic manifest generation for regional scene/routing artifacts.
- Changed sharded scene storage from eager full-deserialization to indexed lazy loading.
- Added a bounded hot scene-tile cache.
- Mounted deployment-controlled spatial data read-only into the backend container.
- Added backend map-tile proxying so the browser no longer owns the map-provider dependency.
- Added map provider configuration to the backend environment.
- Added the Spatial Data Plane operational runbook.

## Architectural intent

The browser is a presentation/device client. Regional routing, scene data, map imagery,
and future vector datasets are provider-controlled backend concerns. Runtime navigation
should consume immutable, versioned regional artifacts instead of public extraction APIs.
- Added backend-controlled base-map, label, and satellite imagery tile endpoints.
- Removed direct ArcGIS raster imagery dependency from the immersive frontend.
