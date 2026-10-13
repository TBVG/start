# Streept R20 — Navigation Route Selection Fix (2026-10-13)

## Root cause addressed

The route-preview effect intentionally avoids re-requesting a route while `routeOptions` is populated. Search-result selection already cleared that array, but selecting a map pin or choosing a parking lot did not. Those actions could therefore change the destination while leaving the previous route selected, and the preview effect would skip requesting a route for the new destination.

## Change

Added one shared destination-reset operation and applied it to search-result selection, map-pin selection, and parking navigation. It invalidates in-flight route requests, clears stale route options and route-derived intelligence, resets the navigation state to planning, and clears maneuver/immersive state before the new destination is committed.

## Checks

- `python scripts/navigation-regression-check.py` — verifies all three destination-selection paths invoke the shared reset and that the reset invalidates stale requests/routes.
- `python browser_css_smoke.py` — passed in the available Chromium environment.
- Frontend dependency installation did not finish within the available time, so a TypeScript/Vite build and Vitest suite could not be run in this pass.
- Live route calculation still requires running Streept's backend and configured routing provider; it is not claimed as end-to-end verified here.

## Next

Continue with end-to-end navigation tests covering route search, route response validation, Start Navigation, GPS permission/secure-context failure, GPS loss, and rerouting. Then address any reproducible UI overlaps using actual app screenshots rather than CSS-only fixtures.
