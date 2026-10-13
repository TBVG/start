# Streept — Billion-Product Foundation Pass

Date: 2026-10-08

This pass continues the navigation-experience reset. It deliberately prioritizes driver trust, interaction reliability, and visual hierarchy over adding new feature surfaces.

## Driver experience

- Active navigation keeps the map as the dominant surface.
- The maneuver cockpit is smaller and more glanceable.
- Secondary parking/layer/intelligence surfaces are suppressed while driving.
- Driver controls use a fixed vertical stack to avoid hit-area collisions.
- Report is a secondary circular action rather than a competing red panel.
- Planning and driving layouts are separated so planning cards cannot leak into the driver view.
- The primary planning action is now `Start navigation`.

## 3D reliability

- Manual 3D dismissal is now persistent for the current maneuver. The navigation loop cannot immediately reopen the scene after the driver presses `2D`.
- Starting a new navigation session clears stale 3D dismissal state.
- Arrival and route reset clear 3D lifecycle state.
- Immersive mode is a true full-screen mode.
- The camera look-ahead was shortened and the target lowered so the camera reads the road surface instead of pointing mostly at the horizon.
- 3D initialization now has explicit loading/error states and a retry/back-to-map path instead of leaving a blank renderer.
- Existing generated-road/OSM scene fallback remains in place.

## Navigation correctness

- Synthetic `depart`/`arrive` routing instructions are no longer allowed to become the persistent driver-facing next maneuver.
- The UI normalizes the maneuver index to the first real driver action when a route is loaded.
- The navigation loop advances past zero-distance synthetic maneuvers before opening a 3D preview.
- This prevents the cockpit from becoming stuck on `Start driving / Now`.

## GPS continuity

- Short browser geolocation gaps remain in continuity mode rather than immediately becoming a driver-facing GPS loss.
- Driver-facing GPS loss is now reserved for a substantially longer interruption (45 seconds while the tab is visible).
- Existing last-fix/dead-reckoning continuity remains active during shorter gaps.

## Verification performed in this environment

- ZIP/source archive extraction succeeded.
- Modified CSS files have balanced braces.
- Source files were inspected for the changed lifecycle paths.
- Global TypeScript parsing was attempted, but dependency installation is unavailable in this runner; therefore a full dependency-backed `tsc`/Vite build was not claimed as verified here.
- Rust/Cargo compilation is unavailable in this runner.

## Product rule

No new intelligence feature should be considered a priority over making search, routing, GPS continuity, turn guidance, 2D/3D transitions, rerouting, arrival, and responsive controls feel trustworthy.
