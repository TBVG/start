# Streept — Release-Candidate Status

## Product spine

Streept now has a single navigation intelligence path from route planning through live driving and immersive presentation:

1. Search / destination planning
2. Trusted OSRM route generation and validation
3. Multi-route decision ranking
4. OSM lane and junction reasoning
5. Local driver execution observations
6. Privacy-conscious community road intelligence
7. Temporal / predictive spatial memory
8. Route-wide intelligence graph
9. Driver guidance confidence and fallback
10. Cesium immersive scene composition
11. Traffic / hazard / parking / billboard world context
12. Offline route persistence and recovery

## Differentiation

The important product asset is not the basemap. It is the learned spatial context attached to the road network: execution difficulty, lane alignment, maneuver outcomes, hazards, junction complexity, and temporal patterns. Every layer is designed to remain useful with sparse data and degrade safely when intelligence is unavailable.

## Zero-cost architecture

- OpenStreetMap geographic data
- Free/public routing and geocoding endpoints during prototype stage
- Postgres/PostGIS
- Rust/Axum backend
- React/Vite frontend
- Leaflet 2D map
- CesiumJS runtime for immersive 3D
- Browser IndexedDB for offline route/scene cache

No paid API key is required by the application architecture.

## Release constraints

The final application still needs to be verified in the user's normal Windows/Docker environment with its installed Node/Rust dependencies. The current coding environment does not have the project's Rust toolchain or installed frontend dependencies, so a full production build is not claimed here. The release package includes a structural Rust gate that runs before dependency installation.

## Next after release candidate

These are expansion tracks, not prerequisites for the current product spine:

- self-hosted OSM/routing infrastructure for scale
- richer real-world traffic providers
- full offline map tiles and offline routing
- larger-scale 3D building/terrain data pipeline
- privacy-preserving fleet learning
- on-device ML for richer prediction
- native iOS/Android driver experience
- automotive integrations


## Current Rust-first release gate

- The old duplicate `backend/src/navigation.rs` module has been removed.
- The canonical Rust navigation module is `backend/src/navigation/mod.rs`.
- Rust navigation analysis, decision, persistent-session, and session-context HTTP endpoints are registered.
- The frontend Rust bridge is present under `frontend/src/navigation/rust/`.
- Live Rust sessions use per-session locks so independent sessions can make decisions concurrently.
- Scene/world context refreshes no longer require restarting the navigation session.
- The route-loading state is not a blocking UI gate; cached routes are committed before live routing returns.
- `scripts/verify-rust-structure.ps1` checks the module layout before dependency installation.


## 2026-10-05 test campaign status

Structural, ingestion, and shell checks pass. The remaining full-build gates require the project toolchains that are intentionally not bundled into this source archive: Rust/Cargo, Docker, and the installed frontend dependency tree/browser runtime. See `STREEPT_TEST_CAMPAIGN_2026-10-05.md` for the exact boundary.


## Consolidated completion pass — 2026-10-09 (R9)

This release candidate consolidates the last navigation reliability and immersive-rendering corrections rather than introducing another isolated visual-only pass.

- The immersive camera now uses Cesium's explicit local heading/pitch orientation with a downward driver sightline. This avoids relying on a hand-built world-space direction/up pair at street-level altitude.
- The 3D scene uses a calm blue sky fallback and disables strong low-altitude atmosphere/fog that could wash out the horizon when imagery is unavailable.
- Procedural road, lane, and junction surfaces use deliberate positive height offsets to reduce sub-decimeter depth-buffer fighting against the globe. Route highlighting is less glowy and less saturated.
- GPS status has one driver-facing source of truth; a stale `navigationHealth` estimate can no longer be displayed beside a contradictory GPS status pill.
- Rust navigation session start/context/step calls are bounded by deadlines. Starting/context requests are cancellable, context updates are latest-wins, observation payloads are capped client-side, and a session that finishes starting after navigation has already stopped is explicitly deleted.
- Added session lifecycle tests for late-start cleanup and stalled-start deadlines.

### Verification boundary

The dependency-independent TypeScript navigation-core typecheck and structural release check run in this environment. The full frontend install did not complete because package retrieval timed out, and this environment does not provide Cargo/Rust or Docker. Therefore this ZIP is a consolidated **release candidate**, not a claim that the full production bundle or live Cesium/GPS experience has passed end-to-end on a real device. Run `scripts/verify.ps1` on Windows with Node 22 and Docker Desktop to perform the full local gate.

## Consolidated feature + responsiveness pass — 2026-10-09 (R10)

This pass preserves the existing Cesium renderer choice and the previously removed fixed-location fallback. It does not reintroduce the deliberately removed MapLibre path.

### Implemented in R10
- **Offline community reporting:** report taps now create a local optimistic marker immediately and never wait for the network. When offline, reports are stored in IndexedDB (bounded to 100 pending items) and queued for replay on reconnection.
- **Safe retry semantics:** reports carry a validated client-generated ID. Migration `006_idempotent_community_reports.sql` adds a unique index and the Rust create-report handler uses `ON CONFLICT` so a retry after an ambiguous network failure cannot create a duplicate incident. Added a Rust integration test for duplicate suppression.
- **Instant stale data:** the service worker now uses stale-while-revalidate for same-origin API GETs and map tiles. A cached response can be returned immediately while fresh data updates the cache in the background. Offline shell/static requests also have safer network-failure handling.
- **Route-wide offline tile warming:** route tile prefetch samples across the full route (including the destination end) instead of consuming its budget only near the first route points. Six bounded workers warm tiles concurrently, with a per-tile timeout; failures never block route planning. Added sample-coverage tests.
- **Regression checks:** release invariants now check the offline queue, idempotency migration, stale-while-revalidate behavior, and route-wide tile sampling.

### Existing feature systems retained
The project already contains Rust navigation session/decision endpoints, community road reports, live traffic and WebSocket events, parking occupancy/check-in/heartbeat, billboard inventory/purchase/moderation/click handling, saved places, trip/route persistence, lane/junction intelligence, and the Cesium immersive view. Their existence in source does not prove production data quality or end-to-end runtime behavior; those still require a complete dependency install, Rust test run, Docker startup, and browser/GPS checks.

### Verification boundary
- `bash scripts/verify-consolidated-release.sh`: passed after the R10 changes.
- `node --check frontend/public/sw.js`: passed.
- `bash -n scripts/*.sh`: passed.
- The dependency-independent navigation TypeScript check passed.
- Full frontend build/Vitest, Cargo tests, Docker Compose validation, real API/database migration execution, and browser visual/GPS checks were not run here because frontend dependencies, Cargo, and Docker are unavailable in this environment. Do not treat this ZIP as end-to-end verified until those checks pass.
