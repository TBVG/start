# Streept R9 — Consolidated Completion Pass — 2026-10-09

## What changed

### Driver camera and scene legibility
- Replaced the hand-derived Cesium direction/up camera frame with explicit local heading, pitch, and roll. The camera stays aimed at the road rather than grazing the horizon.
- Narrowed the field of view to reduce the stretched, game-engine/debug-renderer look.
- Set a stable blue sky and muted land fallback, with the default skybox disabled so that fallback is actually used. Disabled the strong low-altitude atmosphere/fog path that can turn an imagery-miss into a brown/black horizon.
- Lifted generated road/lane/junction surfaces above the ellipsoid by small, consistent offsets to reduce depth-buffer fighting at a camera only a few meters above ground.
- Reduced route-line width/glow/saturation.

### GPS status consistency
- The visible GPS pill now derives its label and visibility from the same `gpsStatus` state. It no longer combines that state with a separate health estimate in the same pill, which could show “GPS unavailable” and “GPS ready” together.

### Rust session lifecycle and latency
- Session creation now times out after 5 seconds; context refresh after 4 seconds; live observation steps after 2.5 seconds.
- Stop/restart aborts pending start/context/step operations.
- Context refresh is latest-wins to prevent an older scene from overwriting a newer one.
- If a server session finishes creation after the local session has been cancelled, the newly created server session is deleted immediately instead of remaining until the stale-session sweep.
- GPS observation payloads are bounded before sending to Rust.
- Added tests for late-session cleanup and a stalled session-start request.

## Verification performed here

- `bash scripts/verify-final.sh` — passed.
- `bash scripts/verify-navigation-core.sh` — passed.
- `npm install --no-audit --no-fund` — timed out while retrieving dependencies; no full frontend test/build result is claimed.
- Cargo and Docker are unavailable in this execution environment; Rust compilation and Docker image/runtime verification remain local release gates.

## Local release gate

From the extracted project root on Windows, run:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1
```

The script installs frontend dependencies, runs the Vitest suite, builds TypeScript/Vite, then builds and smoke-tests the Docker stack if Docker Desktop is running.
