# Streept R4 — Driver-first navigation pass — 2026-10-08

## Purpose
Reduce the two biggest remaining experience problems from the R3 review: planning-screen clutter and the immersive 3D scene disappearing before the maneuver is actually completed.

## Changes
- Planning now opens with one primary start-navigation card. Trip intelligence is an explicit secondary expansion instead of a second large card shown simultaneously.
- The trip-details control now has an accurate `aria-expanded` state and clear labels.
- Immersive 3D no longer exits merely because the car reaches the maneuver's near-distance threshold. A locked maneuver remains visible until actual route progress proves the maneuver was passed, or the route is genuinely lost.
- Removed the default remote terrain mesh from Cesium. Streept's generated road/building geometry is authored against the ellipsoid, so a mismatched terrain mesh could make the road appear detached from the ground and introduced another network dependency during navigation.
- Kept OpenStreetMap imagery as the stable visual base and reduced aerial overlay opacity so road geometry remains readable.
- Increased the generated 3D road hierarchy contrast slightly.
- Made the immersive view favor the 3D surface (38% 2D / 62% 3D) when it is intentionally active.

## Verification
- TypeScript/CSS source edits are structurally balanced.
- Existing Rust navigation import remains on the corrected module path.
- Full npm install/build was not repeated in this pass because the previous environment did not have frontend dependencies installed and the earlier dependency installation timed out.
