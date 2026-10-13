# Streept R10 — feature and responsiveness pass

## Product rule
Keep navigation decisions in Rust; keep browser-only capabilities (GPS/device APIs, Leaflet/Cesium drawing, speech synthesis, and local browser storage) in the browser. No new full-screen loading flow was introduced.

## Changes
1. Offline-first community reporting with immediate local feedback and an IndexedDB retry queue.
2. Rust-backed idempotent report creation via `client_report_id` and migration 006, preventing duplicate reports when a network response is lost and the client retries.
3. Stale-while-revalidate service worker behavior for API GETs and map tiles, serving cached content immediately where available.
4. Bounded parallel map-tile prefetch with route-wide sampling and per-tile timeouts.
5. Regression tests and release invariants for queue/idempotency/tile-coverage behavior.

## Run locally
From the project root:

```powershell
docker compose up --build
```

Then open `http://localhost:3000/`.

## Verification limits
The dependency-independent navigation typecheck, consolidated static invariants, service-worker syntax check, and shell-script syntax check passed in the available environment. Full npm/Vitest, Cargo, Docker, database migration, and browser/GPS verification remain required because those toolchains/dependencies were not available during this pass.
