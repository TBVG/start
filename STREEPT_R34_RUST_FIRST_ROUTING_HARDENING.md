# Streept R34 — Rust-first routing hardening

Scope: navigation route parsing only. This pass deliberately avoids UI, map, GPS, 3D, parking, and unrelated backend changes.

## Changes
- Rust OSRM response parsing now rejects incomplete geometry rather than silently dropping malformed coordinate pairs.
- Routes must contain at least two valid, in-range coordinates and finite, non-negative distance and duration values.
- Added focused unit tests for a valid route, provider `NoRoute` payloads, one-point geometry, out-of-range coordinates, and missing duration.
- Existing primary/fallback provider strategy and API response contract remain unchanged.

## Verification status
- External provider reachability was manually verified from the backend container in the user's logs (both providers returned HTTP 200 and `code: Ok`).
- This environment does not have Cargo installed, so Rust formatting, compilation, and unit tests were **not run here**. Do not treat this ZIP as a verified fix for the existing HTTP 502 until it is built and the live route endpoint is retested.

## Test locally
From the project root in PowerShell:

```powershell
docker compose build backend
docker compose up -d
Invoke-WebRequest -Uri "http://localhost:3000/api/route?from=21.1458%2C79.0882&to=21.1530%2C79.0900" -UseBasicParsing -TimeoutSec 30
docker compose logs --since=2m --tail=200 backend
```

Expected route response: HTTP 200 and a JSON success response containing one or more routes. If it still returns 502, the provider-specific warnings in backend logs are the next evidence needed; the parser tests alone cannot establish the network client's live behavior.
