# Streept R5 — Driver-First Product Pass

## Focus
Reduce competing surfaces on the idle/planning map.

## Changes
- Idle home command center is now the sole planning surface before the user chooses **Plan a trip**.
- The full origin/destination search bar is hidden while the home surface is idle.
- Selecting **Plan a trip** opens the search surface and removes the idle command center, avoiding stacked/duplicated planning UI.
- Existing navigation and destination behavior is preserved.

## Verification
- TypeScript/JSX structural balance checked after the edit.
- Full npm build remains environment-dependent because dependency installation previously timed out.
