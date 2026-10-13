# Streept R17 — routing 502 resilience fix

## Changes

- Added a second OSRM-compatible routing endpoint as the default fallback: `https://routing.openstreetmap.de/routed-car`. The primary remains `https://router.project-osrm.org`.
- Added a per-provider 5-second request deadline. The route handler now has time to try the fallback within the frontend's existing 12-second request timeout instead of letting a stalled primary consume the full budget.
- Kept fallback provider configurable through `ROUTING_FALLBACK_URL` for a managed or self-hosted endpoint.
- Added unit tests for primary/fallback ordering, duplicate elimination, and blank endpoints.

## Verification status

- Docker Compose YAML parsed and routing fallback wiring checks passed.
- Network checks could not run in this build environment because DNS/network access is unavailable.
- Cargo and Docker are unavailable here, so Rust compilation/tests and end-to-end route calculation were not run.
- This improves resilience to one upstream outage; it cannot guarantee routing if both public providers are unavailable, block the region, or lack route coverage. For production reliability, configure a managed or self-hosted routing provider.

## Local verification

From the project directory, run `docker compose up --build`, then visit `http://localhost:3000/` and request a route. If routing still fails, inspect `docker compose logs --tail=200 backend` and verify both routing provider URLs are reachable from the backend container.
