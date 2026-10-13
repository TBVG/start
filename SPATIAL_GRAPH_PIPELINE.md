# Streept First-Party Spatial Graph Pipeline

Streept now has a controlled, versioned spatial graph boundary rather than treating scene JSON and routing-provider output as the long-term map model.

## Dataset flow

`regional OSM source -> scripts/ingest-osm-spatial.py -> immutable graph + scene shards -> PostGIS migration 005 -> Rust navigation decision plane`

The ingestion script is offline-only. It accepts local OSM XML or Overpass-style JSON exports and does not make network calls. It produces deterministic road, node, lane, junction, connector and restriction records plus `/scene-tiles/{z}/{x}/{y}.json` shards.

## Graph model

- road edges: OSM way identity, geometry, hierarchy, one-way direction, speed, surface and access context
- nodes: stable OSM topology anchors
- lanes: lane count, turn indications, change policy and destinations
- junctions: shared-node connectivity, signal presence and deterministic complexity
- lane connectors: physical from-lane -> to-lane transitions with a confidence score
- restrictions: `from`, `via`, `to` topology retained as first-class route constraints
- dataset versions: immutable boundary tying route/scene/graph artifacts together

## PostGIS

Migration `005_spatial_graph.sql` creates the normalized graph. The generated `graph/*.tsv` files are PostgreSQL `\copy` inputs and `load-spatial-graph.sql` loads a complete dataset after migrations have run.

## Runtime

Rust can accept a `SpatialGraphContext` on a navigation session. If a native graph context is not supplied yet, Rust deterministically derives the graph from the pre-generated `SceneContext`, so existing clients remain compatible while the first-party graph is rolled out.

`GET /api/spatial/manifest` exposes immutable dataset metadata. `GET /api/spatial/status` exposes readiness without streaming large datasets. `GET /api/spatial/graph-tile?lat=...&lng=...&zoom=17` lazily returns only the local graph tile. The Rust graph store uses the same shards without loading the region into RAM.

## Production rule

Public Overpass/routing services are development fallbacks, not the production spatial-data SLA. A deployed region should have one dataset version covering its graph, scene tiles and routing artifact.
