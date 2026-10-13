# Streept regional routing data

Production Streept should use regional, operator-controlled routing data instead of making a public routing service part of the application SLA.

1. Obtain an OSM PBF for the region you intend to serve.
2. Put it here as `region.osm.pbf` (or pass another path to the build script).
3. Run `scripts/build-osrm-region.sh ./routing-data/region.osm.pbf` or the PowerShell equivalent.
4. Start the self-hosted router with the Compose `routing` profile.
5. Set `OSRM_URL=http://osrm:5000` for the backend.

Do not commit large PBF/OSRM binaries to the Git repository. Keep the generated routing dataset in deployment storage/object storage and version it separately from application code.
