# Streept R6 — Driver Decision Pass

## Purpose
Reduce planning clutter and make immersive navigation read as a driving surface rather than a debug/feature showcase.

## Changes
- Destination selection now opens the compact **Trip Preview** by default.
- Full Trip Intelligence remains available through the explicit **Trip details** action.
- Selecting a new destination resets the preview to the compact state.
- Immersive mode hides non-driver route/credit labels and gives the scene more visual dominance.
- Added a subtle first-person lower-frame vignette to make the street-level camera read as a vehicle view without adding a permanent dashboard widget.

## Verification
- Source structure and stylesheet balance checked after edits.
- Full npm build was not run because dependency installation previously timed out in this environment.
