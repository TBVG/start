# Streept Alpha 177 — Spatial Graph Runtime Pass

## Strategic objective

Move Streept toward a first-party navigation intelligence platform whose map, topology, visual world, and driver decisions are controlled by one versioned spatial data boundary.

## Completed in this pass

### First-party spatial graph
- Added `backend/src/spatial_graph.rs` as the Rust navigation representation for roads, lanes, junctions, connectors, and turn restrictions.
- Rust navigation can accept an explicit `SpatialGraphContext` while remaining backward-compatible with existing clients.
- Existing `SceneContext` is converted into the same graph representation when a native graph payload is not supplied.

### Lazy regional graph runtime
- Added `backend/src/spatial_graph_store.rs`.
- Graph tiles are indexed by `z/x/y` at startup and deserialized only when requested.
- 5-minute hot cache with a bounded 512-tile residency budget.
- Navigation session startup automatically hydrates the local graph tile from the route anchor when deployed graph shards exist.
- Added `/api/spatial/graph-tile` for native clients and controlled runtime consumers.

### PostGIS graph model
- Added migration `005_spatial_graph.sql`.
- Dataset version, nodes, ways, way-node topology, lanes, junctions, physical lane connectors, and turn restrictions are normalized and indexed.
- Every graph row is tied to an immutable dataset version.

### Offline ingestion
- Added `scripts/ingest-osm-spatial.py`.
- Supports local OSM XML and Overpass-style JSON exports without making runtime network calls.
- Produces deterministic graph JSONL/TSV artifacts, lazy graph tiles, scene tiles, and a versioned manifest.
- Builds shared-node junction topology and deterministic lane connectors.
- Preserves OSM turn restrictions.
- Generates roadside building/point context for scene tiles.

### Dataset integrity
- Spatial manifest schema advanced to version 2.
- Graph, graph-tile, scene, and routing artifacts share one dataset version.
- Production backend startup rejects an inconsistent/missing spatial manifest.
- Added `/api/spatial/status` and spatial readiness metadata to `/ready`.

### Navigation bridge
- Frontend now sends the planned next OSM way identity to the Rust session when available.
- Rust can enforce explicit graph restrictions using current and next way identities.
- Existing raw-GPS/off-route/Rust-authority behavior remains intact.

## Deliberately not claimed

This pass does not claim that a worldwide map dataset, self-hosted geocoder, live lane-positioned traffic fleet, or Apple-scale production infrastructure already exists. Those require real regional source data, deployment capacity, and field validation.

The important architectural change is that those systems now have a controlled place to plug into without making React or a public routing API the system of record.
