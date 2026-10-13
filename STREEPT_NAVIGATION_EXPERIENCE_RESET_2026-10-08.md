# Streept Navigation Experience Reset — 2026-10-08

This pass addresses the navigation experience before adding more product features.

## Driver UX
- Active navigation now suppresses planning/dashboard chrome that competed with the map.
- Navigation cockpit is compact and follows a single hierarchy: next maneuver, map, trip status.
- Parking/intelligence/copilot cards are hidden during active driving unless surfaced by a dedicated flow.
- Report, recenter, zoom and utility controls are kept as secondary controls.
- Planning search is centered and constrained rather than spanning arbitrary map space.

## 3D lifecycle
- 3D is now a full-screen navigation scene instead of a 43/57 split.
- Once a complex maneuver opens 3D, GPS jitter/presentation recalculation cannot close it.
- The scene stays open until the maneuver is passed or the driver explicitly returns to 2D.
- A visible `2D` exit control is provided inside the immersive scene.
- 3D HUD was reduced and moved away from the center of the scene.
- Aerial imagery is intentionally subdued and the driver camera now looks toward the road surface instead of nearly level at the horizon.

## GPS resilience
- Browser geolocation keeps high accuracy but allows a 5-second cached fix and a 12-second acquisition timeout.
- A transient browser gap is tolerated for 20 seconds before the UI calls it a true GPS loss.
- Dead reckoning remains active during short continuity gaps.

## Verification
- Brace/parenthesis structural checks pass for the modified TSX files.
- System TypeScript parsing reached the project but could not perform a real type-check because dependencies were not installed; `npm install` timed out in the runner.
- Full Docker build must be run on the user's Windows Docker environment before this pass is called tested.
