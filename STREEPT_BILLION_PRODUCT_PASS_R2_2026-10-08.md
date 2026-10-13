# Streept — Billion Product Pass R2 — 2026-10-08

This pass continues the driver-first product rebuild. It is intentionally focused on reducing cognitive load and preventing weak visual states from being exposed as navigation experiences.

## Product changes

- Active navigation now suppresses planning/search/dashboard/layer/parking/billboard/crowded intelligence surfaces.
- The active navigation cockpit is compact and centered instead of occupying a large map corner.
- Healthy GPS is silent during driving; GPS warnings surface only when the fix is actually weak/lost.
- Starting navigation explicitly restores map-follow mode and recenters on the driver.
- Report and recenter controls remain available without competing with the maneuver card.
- Parking, billboard, parked-car and persistent report pins are removed from the active-driving map surface.
- Distance units now follow the browser locale instead of hard-coded miles; non-US locales use metric.
- Immersive 3D is full-screen rather than a 43/57 split pane.
- 3D cannot be auto-triggered until real scene road geometry exists. A clean 2D route is preferred over an empty 3D world.
- Immersive loading is non-blocking; an actual render failure provides explicit recovery controls.
- 3D controls are kept compact and separated from the navigation instruction.
- The immersive trip summary now uses locale-aware distance units.
- The synthetic `depart` maneuver remains excluded from driver-facing guidance.

## Verification performed in this environment

- ZIP archive integrity check: passed.
- CSS brace/structure checks: passed for modified stylesheets.
- TypeScript parser/compiler was invoked globally. Full type-check could not complete because project dependencies (`react`, `react-dom`, `axios`, etc.) are not installed in this runner; `npm install` timed out in the runner. No dependency-independent syntax failure was reported before the missing-module/type cascade.
- Rust/Docker full build was not available in this runner and must be verified on the user's Docker machine.

## Product standard

This is still not being labeled production-ready or billion-dollar-ready. The goal of this pass is to make the next local run materially closer to the navigation behavior expected from Google Maps/Apple Maps: one primary instruction, a quiet map, reliable follow mode, and immersive mode only when it has enough scene data to be useful.
