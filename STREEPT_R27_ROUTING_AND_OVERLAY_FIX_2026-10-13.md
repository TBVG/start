# Streept R27 — Routing Reliability & Overlay Collision Fix

## Changes

- Increased the backend's per-provider routing request deadline to 8 seconds so slower public OSRM-compatible providers have more time to return route geometry.
- Increased the frontend route request deadline to 20 seconds to allow the backend to try its configured primary and fallback routing providers before the browser aborts the request.
- Added provider endpoint normalization regression coverage to ensure trailing slashes do not produce malformed route URLs.
- Reworked final responsive overlay rules so the theme control stays within the viewport, the Plan / Review / Drive progress rail has its own readable surface, and the Report action has a reserved bottom-right position instead of competing with turn-by-turn instructions.
- Added automatic native tooltips for buttons without an existing title, using their accessible label or visible text. State-changing controls update their tooltip labels when their accessible label changes.
- Added consistent visible keyboard focus styling for controls.

## Verification status

Passed in this build environment:

- `python scripts/navigation-regression-check.py`
- `python browser_css_smoke.py` (fixture/static smoke checks only; not a live screenshot audit)
- `bash scripts/verify-final.sh`
- `bash scripts/verify-navigation-core.sh`
- `bash scripts/verify-consolidated-release.sh` (if available in the included scripts; see command results from the release process)
- ZIP integrity check

Not verified here:

- Full frontend TypeScript/Vite build and Vitest suite: `npm install` could not complete within the environment's 180-second limit.
- Rust tests and live Docker runtime: Cargo and Docker are not available in this build environment.
- A real route from the user's machine: the source console showed provider/API failures, but no backend container logs were available here to confirm whether the public routing providers are currently reachable from that machine.

This is a reliability and layout correction candidate, not a claim that live external routing has been proven end-to-end. If routing still fails after this build, backend logs from `docker compose logs --tail=200 backend` are required to distinguish provider timeout/rate-limit from a network or container issue.
