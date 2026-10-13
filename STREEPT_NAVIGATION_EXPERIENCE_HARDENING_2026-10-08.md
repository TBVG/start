# Streept Navigation Experience — Full Hardening Pass — 2026-10-08

This pass intentionally stops feature expansion and fixes the driver-facing navigation experience first.

## Driver UI
- Active navigation suppresses planning/search/dashboard overlays.
- Duplicate turn-by-turn UI is hidden while the navigation cockpit is active.
- Parking, billboard, report-marker, Copilot, spatial-cue and layer clutter is removed from the driving surface.
- Navigation cockpit is centered, compact and limited to maneuver, trip status and essential controls.
- GPS status is represented inside the cockpit instead of competing with it at the top of the map.
- Report, recenter and zoom controls have non-overlapping positions.
- Leaflet's duplicate built-in zoom control is disabled in favor of the Streept control.
- Planning cards are placed in separate vertical zones so the destination panel and Start button cannot overlap the search UI.
- `depart` is converted to driver-facing `Start driving` / `Now` language.

## 3D navigation
- 3D is a full-screen navigation mode rather than a split-screen panel.
- Locked 3D scenes remain locked through GPS jitter and temporary target-selection gaps.
- A scene closes only when its maneuver is actually passed, the route is genuinely lost, or the driver exits.
- Manual 3D opening now locks to the current maneuver instead of immediately being overridden by the GPS presentation effect.
- 3D camera controls now affect the persistent camera-follow loop instead of being immediately overwritten on the next animation frame.
- Added working camera reset, zoom-in and zoom-out controls.
- OpenStreetMap imagery is used as a stable ground layer; aerial imagery is only a subtle enhancement.
- Minimal visible map attribution is retained.
- 3D HUD is constrained to small driver-facing cards rather than full-width dashboard panels.

## GPS / route continuity
- Browser GPS timeout increased to tolerate normal acquisition gaps.
- Short GPS interruptions keep the last trustworthy position instead of immediately declaring a signal loss.
- Driver-facing GPS loss is now based on a longer stale threshold.
- Dead reckoning updates the canonical navigation engine snapshot so continuity state is not invisible to downstream Rust decisions.
- Nearby parking/report/billboard data no longer refetches on every GPS coordinate update.
- Live traffic polling no longer restarts on every GPS coordinate update.
- Off-route detection counts actual GPS samples rather than repeated React effect executions, reducing false reroutes.
- Off-route rerouting requires multiple consecutive samples unless Rust has a sufficiently confident off-route decision.
- Arrival fallback requires the driver to be physically near the planned route as well as near the destination.

## Build correctness
- Preserved the corrected crate-root spatial graph import:
  `crate::navigation::geometry::point_to_polyline_distance_meters`.
- Removed the known unnecessary Rust `mut` warning in the navigation runtime.
- Fixed TypeScript type errors in immersive scene chunk-set handling.
- Fixed the `Location` → `RouteCoord` fallback conversion in the immersive renderer.
- Fixed the `spatialNavigationEngine` maneuver/projection union narrowing issue.
- Frontend source type-check parsing was run with the global TypeScript compiler; no syntax/type errors were found in the modified files apart from expected dependency/environment resolution errors because `node_modules` is not installed in the runner.

## Verification limitation
The runner could not complete `npm install`, so a full dependency-backed Vite/TypeScript build and Docker build cannot be honestly claimed here. The project should only be considered locally tested after the Windows Docker build succeeds.
