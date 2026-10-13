# Streept R28 — Right Control Rail & Routing Retry Budget

## Changes
- Consolidated active-driving right-edge controls into a single final responsive CSS rule set to prevent report, locate, zoom, and map utility controls from colliding.
- Restored a readable, properly centered Report label instead of the previous narrow icon-only override.
- Kept the turn-by-turn panel scrollable and gave the AR entry point explicit visible-button styling when its existing route/destination condition is met.
- Increased the frontend route request deadline to 25 seconds and per-provider backend request deadline to 10 seconds so a slow primary routing service has more time to fail over to the configured secondary provider.

## Verification
- `python scripts/navigation-regression-check.py` — PASS
- `python browser_css_smoke.py` — PASS (fixture-level CSS smoke check, not a live browser viewport audit)
- `bash scripts/verify-final.sh` — PASS
- `bash scripts/verify-navigation-core.sh` — PASS
- ZIP integrity check — performed after packaging

## Limitations
- A live end-to-end route request was not available in this build environment. The longer deadline helps provider failover but does not prove that the upstream routing services are reachable from the user's Docker environment. If routing still fails, backend logs are needed to identify the specific upstream error.
- Full frontend build, Playwright viewport run, Docker integration test, and Cargo suite were not run here.
