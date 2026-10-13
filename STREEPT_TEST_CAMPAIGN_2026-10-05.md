# Streept Test Campaign — 2026-10-05

## Verified in the available build environment

- ZIP extraction and project structure: PASS
- Python ingestion/manifest scripts: PASS (`py_compile`)
- Shell scripts: PASS (`bash -n`)
- Spatial OSM fixture ingestion: PASS; generated roads, lanes, junctions, connectors, graph tiles, scene tiles and versioned manifest
- Final structural verification script: PASS
- Production Dockerfiles/configuration inspected
- 107 frontend Vitest files discovered
- 8 Rust unit-test locations discovered
- No TODO/FIXME markers found in frontend/backend source
- Spatial-observation ingestion received an explicit per-IP rate limit during this campaign
- Frontend Vite environment declarations corrected for map-tile build variables
- GitHub Actions npm cache dependency was corrected so the workflow no longer requires a nonexistent package-lock.json

## Environment blockers

This runner does not contain Rust/Cargo, Docker, Chromium/Playwright, or the installed frontend dependency tree. The frontend dependency install exceeded the available execution window, and offline lockfile generation was unavailable because registry metadata was not cached.

Therefore the following require the user's Docker/Node environment or CI:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`
- `npm test`
- `npm run build` after dependencies are installed
- full `docker compose up --build`
- live API/DB integration tests
- Chromium visual/browser interaction tests

The absence of Cargo/Docker here is an execution-environment limitation, not a passing result.
