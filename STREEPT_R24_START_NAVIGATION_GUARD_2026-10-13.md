# Streept R24 — Start Navigation Guard

## Change
- Validate destination and selected route before changing map-follow mode, clearing guidance state, recording a navigation-start metric, or dispatching the navigation START transition.
- When Start Navigation is triggered without a destination, show: `Choose a destination before starting navigation.`
- When no usable route is selected, show: `Your route is not ready yet. Choose a route or try calculating it again.`
- Extend `scripts/navigation-regression-check.py` to enforce validation ordering and the two user-facing messages.

## Verification
- `python scripts/navigation-regression-check.py` — PASS (source-level regression checks).
- `python browser_css_smoke.py` — PASS (CSS smoke fixture only).
- Full frontend build, Vitest suite and live backend/browser navigation — NOT VERIFIED. Dependencies are not confirmed installed in this environment.

## Scope note
This is a defensive navigation-start fix. It does not establish that routing, GPS, maneuver progression, arrival, or responsive UI is production-ready; those require successful build and end-to-end runtime verification.
