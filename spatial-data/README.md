# Streept Spatial Data

This directory is a deployment mount for an immutable regional dataset. It is intentionally not populated by the application source tree because real regional OSM/routing artifacts are large.

Expected layout:

```text
spatial-data/
  manifest.json
  graph/
    nodes.tsv
    ways.tsv
    way_nodes.tsv
    lanes.tsv
    junctions.tsv
    connectors.tsv
    restrictions.tsv
    *.jsonl
  graph-tiles/
    17/<x>/<y>.json
  scene-tiles/
    17/<x>/<y>.json
  routing/
    region.osrm*
```

Build the graph and scene shards offline with:

```text
python scripts/ingest-osm-spatial.py <regional.osm|overpass.json> <region> <dataset-version> spatial-data
```

Then load the generated graph into PostGIS with migrations already applied:

```text
cd spatial-data
psql "$DATABASE_URL" -f load-spatial-graph.sql
```

The loader uses relative `graph/*.tsv` paths. The backend reads the manifest and scene shards read-only. Never mutate a live dataset in place; publish a new dataset version and switch the manifest atomically.
