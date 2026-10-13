# Streept R22 — Navigation lifecycle and recovery

Date: 2026-10-13

## Changes in this pass

- Added an in-navigation route-update failure panel. Previously, a reroute failure could set `routeError` while the driver was already in the cockpit, but the existing error display belonged to the trip-planning card, which is hidden during active navigation. The active cockpit now shows the failure and offers a retry using the latest live location and the same destination.
- Kept retry within the current navigation session (`loadRoute(userLocation, destination, true)`) rather than forcing the driver back to trip planning.
- Extended `scripts/navigation-regression-check.py` to guard against regressions in destination reset behavior and active reroute error recovery.
- Carries forward R21's actionable GPS permission/availability diagnostics and R20's stale-route invalidation when a new destination is selected.

## Verification

- `python scripts/navigation-regression-check.py` — PASS.
- `python browser_css_smoke.py` — PASS. This is a Chromium CSS fixture smoke test, not a full application end-to-end test.
- `bash scripts/buildability-check.sh` — NOT VERIFIED. The frontend dependencies are not installed in this environment; the TypeScript build cannot resolve React/Vitest packages. Docker is also unavailable here.
- Full live routing, GPS device behavior, and real application responsive screenshots remain unverified. Do not treat this archive as proof that all navigation or layout issues are resolved.

## Run locally

Use Node.js 22.x (the frontend package declares `>=22.0.0 <23`), then from `frontend/` run `npm ci`, `npm test`, and `npm run build`. For browser E2E tests, use `npm run test:e2e` after the app's required backend/services are available.
