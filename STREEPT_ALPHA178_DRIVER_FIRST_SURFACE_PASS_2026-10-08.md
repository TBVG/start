# Streept Alpha 178 — Driver-First Surface Pass

## Purpose
Reduce active-navigation UI to a strict visual hierarchy: next maneuver, quiet trip status, and safe controls.

## Changes
- Removed active-driving brand, journey rail, layer/zoom utilities, turn-by-turn duplicate card, parking/coplanilot surfaces and live-data banners.
- Simplified the maneuver cockpit and removed GPS-lock text from the destination header.
- Moved ETA/speed/remaining-time into a quiet bottom-center status shelf.
- Moved recenter/3D/voice into a single bottom-right control cluster.
- Moved report to bottom-left to prevent control collisions.
- Kept high-priority spatial cues in one stable slot.
- Added responsive rules for small screens.
- Preserved immersive 3D as a separate full-screen navigation mode.

## Verification
- Archive contents inspected after modification.
- Frontend dependency installation was attempted but timed out in the build runner, so a full `npm run test:all` could not be executed here.
