#!/usr/bin/env bash
set -euo pipefail

# Build a self-hosted OSRM MLD dataset from a regional OSM PBF.
# Usage: ./scripts/build-osrm-region.sh ./routing-data/region.osm.pbf
PBF="${1:-./routing-data/region.osm.pbf}"
BASE="${PBF%.osm.pbf}"
DIR="$(cd "$(dirname "$PBF")" && pwd)"
FILE="$(basename "$PBF")"

if [[ ! -f "$PBF" ]]; then
  echo "Missing OSM PBF: $PBF" >&2
  exit 1
fi

docker run --rm -v "$DIR:/data" osrm/osrm-backend:v5.27.1 \
  osrm-extract -p /opt/car.lua "/data/$FILE"
docker run --rm -v "$DIR:/data" osrm/osrm-backend:v5.27.1 \
  osrm-partition "/data/$(basename "$BASE").osrm"
docker run --rm -v "$DIR:/data" osrm/osrm-backend:v5.27.1 \
  osrm-customize "/data/$(basename "$BASE").osrm"

cp "$BASE.osrm" "$DIR/region.osrm"
for f in "$BASE".osrm.*; do cp "$f" "$DIR/$(basename "$f" | sed "s/$(basename "$BASE")/region/")"; done

echo "Built routing-data/region.osrm and companion files."
