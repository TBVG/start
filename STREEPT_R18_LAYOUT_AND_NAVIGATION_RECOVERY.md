# Streept R18 — layout containment and navigation recovery

## Changes

- Added a final responsive layout contract to the navigation view to contain floating panels within the map viewport.
- Added panel-level scrolling and height limits so smaller screens and short landscape viewports do not push controls off-screen.
- Tightened mobile trip-search field sizing and prevented long destination labels from expanding panels horizontally.
- Added safe-area-aware viewport sizing for mobile browser chrome and moved the legal notice away from the bottom-right map controls on narrow screens.
- Made low-information route request failures explain that the routing service or connection is unavailable, instead of surfacing a vague browser network error.

## Verification

- `python browser_css_smoke.py`: passed against the installed system Chromium.
- Frontend `npm install` did not complete within the available execution window, so TypeScript/Vite build and Vitest tests could not be run in this environment.
- Live route navigation still requires the backend, database, and routing provider to be running; a source-only check cannot certify those external dependencies.

## Important limitation

This is a targeted recovery pass, not a claim that every UI element or live-navigation path has been fully validated. The next pass should run the app end-to-end at desktop, mobile portrait, and mobile landscape sizes with browser console/network capture.
