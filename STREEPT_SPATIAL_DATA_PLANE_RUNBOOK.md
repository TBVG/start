# Streept Spatial Data Plane Runbook

The production architecture is intentionally split into two planes:

```text
OSM/provider data
      |
      +--> regional routing dataset --> OSRM-compatible routing
      |
      +--> normalized spatial data --> PostGIS / scene generation
                                      |
                                      v
                                Streept scene tiles
                                      |
                                      v
Client -> Streept backend -> Rust Spatial Intelligence Core -> UI
```

## Rules

- Public OSM/Overpass/Photon endpoints are development/default providers, not the production SLA.
- Production scene rendering should use pre-generated Streept scene tiles.
- Regional routing data is versioned independently from application releases.
- Raw GPS traces are not required for the spatial-learning loop.
- Provider-specific code belongs at the backend boundary; Rust navigation policy remains provider-neutral.
- Scene and routing datasets must be refreshed independently so a map-data refresh does not require a frontend release.
