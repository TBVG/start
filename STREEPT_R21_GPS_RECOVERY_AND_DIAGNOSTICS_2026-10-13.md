# Streept R21 — GPS Recovery and Diagnostics (2026-10-13)

## Changes

- Added explicit handling for browser contexts where geolocation cannot work: non-secure origins and browsers without geolocation support.
- Added actionable messages for geolocation permission denial, unavailable device location, and timeout errors.
- On GPS errors after at least one fix, keep the last known location and show that Streept is attempting to reconnect rather than implying the position is current.
- Clear the GPS diagnostic when a fresh position arrives.
- Constrain and wrap the GPS status panel so verbose diagnostics do not push it off-screen on small viewports.
- Added focused unit tests for the diagnostics helper.

## Verification

- `python scripts/navigation-regression-check.py` — PASS.
- `python browser_css_smoke.py` — PASS (CSS smoke fixture; not a full application screenshot suite).
- `npm install --ignore-scripts --no-audit --no-fund` — timed out in the environment. Therefore the new Vitest tests, TypeScript build, and full frontend test suite could not be executed here.
- Live GPS and turn-by-turn behavior still require a running browser/device and configured backend/routing provider; not claimed as end-to-end verified.

## Next

Continue tracing Start Navigation, route freshness, GPS continuity, and rerouting; then run browser-level interaction tests once dependencies can be installed.
