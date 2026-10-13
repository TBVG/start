# Streept R19 — responsive layout and regression QA

## Changes

- Added a final responsive overlay-arbitration layer to `NavigationView.css` to constrain floating surfaces, form controls, Leaflet controls, and long labels to their containing viewport.
- Added narrow-screen and short-landscape-specific sizing/positioning for search, navigation cards, maneuver instructions, and map location controls.
- Added `frontend/tests/e2e/responsive-layout.spec.ts` with six viewport profiles: desktop, small laptop, tablet portrait, phone portrait, 320px phone, and phone landscape. The tests attach screenshots and structured audits for document overflow, visible controls outside the viewport, and severe floating-panel collisions.

## Verification status

- Source edits and archive structure verified.
- Runtime Playwright execution still depends on the frontend dependencies and the app being available at `STREEPT_BASE_URL` (default `http://localhost:3000`).
- These tests are deliberately strict and may expose remaining collision cases; those failures are actionable evidence, not a reason to weaken the assertions.
- Live routing correctness still requires end-to-end checks against the backend and at least one working routing provider.
