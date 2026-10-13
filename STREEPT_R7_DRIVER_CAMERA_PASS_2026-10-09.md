# Streept R7 — Driver Camera / World Readability Pass

## Goal
Remove the remaining debug-like camera transition and make the immersive view read immediately as a driver camera rather than a 3D map fly-through.

## Changes
- Removed the initial Cesium `flyTo` establishing animation from navigation.
- Seeded the first camera directly on the driver sightline when GPS is available.
- Reduced camera look-ahead so the road occupies more of the frame and the horizon is less dominant.
- Slightly reduced camera height/back offset for a more human-eye/vehicle perspective.
- Increased camera smoothing modestly to reduce visible GPS stepping without making turns feel delayed.
- Added a restrained lower-frame hood/shadow treatment instead of another information HUD.
- Reduced the visual prominence of the scene attribution badge.

## Verification
Static source structure was checked after the edits. Full npm build remains environment-dependent because dependency installation previously timed out in this environment.
