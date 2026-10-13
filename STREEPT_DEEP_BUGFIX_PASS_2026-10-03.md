# Streept Deep Navigation Bug-Fix Pass — 2026-10-03

Baseline: `Streept-rust-navigation-core-complete-2026-10-02-fixed-frontend-build.zip`

## Fixed

1. **Raw GPS authority**
   - Rust session steps now receive the last accepted raw GPS location.
   - The UI position remains raw GPS; the engine keeps the route-snapped match separately.
   - This prevents route snapping from hiding genuine off-route movement.

2. **Rust tracking deduplication freeze**
   - Removed the frontend signature gate that discarded repeated Rust decisions.
   - Every accepted Rust decision can update progress, maneuver distance, off-route state, arrival, and phase even when the driver action string is unchanged.

3. **Rust state/driver inconsistency**
   - Rust computes route tracking before driver policy.
   - Stateful sessions pass previous progress into the same tracking calculation.
   - Off-route state now produces a matching `reroute` driver decision and `rerouting` navigation phase.

4. **False arrival while off-route**
   - Arrival now requires both route adherence and destination proximity.

5. **Maneuver cursor disagreement**
   - Spatial maneuver selection now uses the same monotonic route progress used by route tracking.

6. **Stale Rust authority**
   - Rust requests have a 2.5s timeout.
   - If Rust results are stale for more than ~3s, the frontend clears Rust authority and resumes the local resilience path.

7. **Server navigation-session leak**
   - Added `DELETE /navigation/session/:session_id`.
   - Frontend session teardown performs best-effort `keepalive` cleanup.

8. **Test cleanup**
   - Removed the duplicated Rust `#[test]` attribute.
   - Added regression coverage for raw-route separation, off-route rerouting, arrival gating, monotonic session progress, and Rust-authority clearing.

## Not generated in this environment

`frontend/package-lock.json` and `backend/Cargo.lock` remain absent because this environment cannot reach the package registry and does not have Cargo installed. The source changes themselves do not depend on either lockfile.

## Local verification

The baseline build was already confirmed by the project owner before this pass. This environment cannot rerun the complete Docker/Cargo verification because Docker and Cargo are unavailable here, and npm dependency installation is blocked by registry DNS/network access.

Recommended local verification command remains:

```powershell
docker compose up --build
```

Then run the repository verification script using the existing PowerShell execution-policy workaround if needed.
