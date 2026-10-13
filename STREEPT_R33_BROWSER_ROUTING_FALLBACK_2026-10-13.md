# Streept R33 — Browser routing fallback

## Scope

This pass targets only route calculation failing with `Routing is temporarily unavailable. Your trip has not started.`

## Change

When the backend `/route` request fails or returns no usable route, the frontend now tries the configured public OSRM-compatible routing endpoints directly from the browser. It accepts only successful OSRM responses with at least two valid geographic coordinates, converts their route geometry and turn steps into the app's existing route model, and persists successful routes to the existing cache. It never synthesizes a drivable route from a straight line. If the direct providers also fail, the error now includes their failure reasons to support diagnosis.

## Verification limits

- Source-level change reviewed.
- Full TypeScript build, Vitest, live provider calls, and browser navigation are not verified in this environment because frontend dependencies are not installed and live network/browser access is unavailable.
- Public routing providers can still be unreachable or rate-limited; the browser fallback is a resilience path, not a guarantee of external service availability.
