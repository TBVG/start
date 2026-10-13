# Streept R23 — Route Identity Guard

## Changes
- Swapping custom start and destination now invalidates the prior route and in-flight route requests before endpoints are changed, preventing stale reverse-direction routes from remaining selectable.
- Stopping navigation clears stale route-update errors before returning to planning.
- Retains R20 destination reset, R21 GPS diagnostics, and R22 active-navigation reroute error/retry work.

## Verification
- `python scripts/navigation-regression-check.py` — PASS (source-level regression checks for destination selection, reroute recovery, GPS diagnostics, endpoint swaps, and stop-navigation cleanup).
- `python browser_css_smoke.py` — PASS (CSS smoke fixture only).
- Full TypeScript/Vite build and end-to-end live navigation remain unverified because frontend dependency installation previously timed out. This package should not be considered production-ready until those checks run successfully.
