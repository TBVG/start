# Streept UI/UX Code Audit — 2026-10-04

Baseline: `Streept-deep-bugfix-2026-10-03.zip`

## Scope

Reviewed the frontend visual/interaction surface with emphasis on:

- `NavigationView.tsx` and `NavigationView.css`
- `ImmersiveTurnView.tsx` and `ImmersiveTurnView.css`
- `ArOverlay.tsx` and `ArOverlay.css`
- `App.tsx`, `App.css`, `index.css`, and `useTheme.ts`
- rendered buttons, controls, overlays, map controls, responsive CSS, theme rules, and external visual dependencies

## Confirmed fixes

1. **Navigation options button was dead.** The `•••` control advertised navigation options but had no handler or panel. It now opens a compact options panel with center map, 2D/3D, voice, and end-navigation actions.
2. **Immersive 3D controls were dead.** Speaker, recenter, and zoom controls had no behavior and were incorrectly wrapped in `aria-hidden`. They now have real actions and accessible labels.
3. **Immersive trip-summary collapse was dead.** The collapse button now actually collapses the summary and exposes a restore control.
4. **3D renderer sizing was fragile after split-view changes.** A `ResizeObserver` now calls Cesium `viewer.resize()` whenever the hidden/visible pane acquires a real size.
5. **AR camera unsupported-browser path could throw.** Optional chaining was followed by `.then()` on a potentially undefined value. The code now explicitly checks `mediaDevices.getUserMedia` before calling it and shows a usable error.
6. **Mobile turn-instruction/report controls could overlap.** The final responsive CSS had overridden an earlier safe width constraint. The turn-instruction panel now reserves the report-control column on small screens.
7. **Home map-intelligence strip competed with the brand/GPS stack.** Its desktop position was moved below the top identity/search controls, and it is hidden during active navigation where the cockpit already carries the primary live-navigation signals.
8. **Route color language was inconsistent.** The map legend and navigation progress/lane states contained stale hard-coded blue values while the current route language is electric green. Relevant visual rules now use the route tokens.
9. **Light-theme readability was incomplete for the map-intelligence/cockpit controls.** Added light-theme surface/text rules for those controls.
10. **The repository CSS smoke test used a stale absolute path.** `browser_css_smoke.py` now resolves the project root from its own location and includes a mobile overlap check.

## Automated checks performed

- TypeScript transpilation/syntax check for the three modified TSX components: **PASS**.
- Static scan of JSX buttons: **0 buttons without an interaction handler**.
- CSS brace-balance check across the primary frontend stylesheets: **PASS**.
- Browser-based CSS smoke test with Chromium at desktop and mobile dimensions: **PASS**.
- Static JSX class-to-CSS scan: 199 static classes found; only `is-valid` (a dynamic modifier already styled) and `trip-search-results--smart-home` (inherits the base results styling) were not standalone selectors.

## Runtime-build limitation

A full Vite build could not be executed in this environment because the package registry is unavailable and the extracted project does not contain `node_modules`. The existing global TypeScript compiler therefore reports missing React/Axios/Vitest modules; the changed TSX files themselves transpile successfully.

This pass is therefore a **code-level UI/UX audit plus browser CSS smoke test**, not a claim of full end-to-end browser interaction with the user's Docker instance.
