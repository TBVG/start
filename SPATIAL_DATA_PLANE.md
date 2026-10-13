# Streept Spatial Data Plane

The Spatial Data Plane separates **dataset generation** from **navigation runtime**.
The backend should consume immutable regional artifacts rather than contacting public
map extraction services during a driver's request.

## Runtime layout

```text
spatial-data/
├── manifest.json
├── scene-tiles/
│   └── 17/12345/23456.json
└── routing/
    └── region.osrm*
```

The Docker backend mounts this directory read-only at `/data/spatial`.

## Build a manifest

```powershell
python scripts/build-spatial-manifest.py india-01 2026.10.05 .\spatial-data\manifest.json .\spatial-data\scene-tiles .\spatial-data\routing\region.osrm
```

The manifest is metadata, not a download endpoint. The API exposes it at
`GET /api/spatial/manifest` so clients can atomically invalidate cached spatial data
when `dataset_version` changes.

## Scene tiles

Scene tiles are indexed at startup and loaded lazily. The backend no longer
materializes every tile's `SceneContext` into RAM when a sharded scene dataset is
used. A small hot cache keeps recently requested tiles resident.

## Routing

Regional OSRM data is generated outside the application request path. See
`routing-data/README.md` and `scripts/build-osrm-region.*`.

## Production rule

Do not use public Overpass or public routing services as part of the production
navigation SLA. They may exist as development providers or data-ingestion sources,
but runtime navigation should consume Streept-controlled regional artifacts.
