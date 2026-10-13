# Streept R14 — Wine Ash + Turquoise brand pass

## Palette
- Wine Ash: `#32292F` — dark theme foundation.
- Turquoise: `#99E1D9` — primary brand accent, active controls, selected navigation UI and live-data accents.
- Warm off-white: `#F7F5F6` — dark-theme primary text.
- Muted mauve-grey: `#C9C2C7` — secondary dark-theme text.

## Implementation
- Updated the shared CSS design tokens in `frontend/src/App.css`, so existing components inherit the new palette without scattered per-component overrides.
- Dark mode uses Wine Ash surfaces and turquoise accents.
- Light mode uses pale mint surfaces with Wine Ash typography and a darker turquoise accent for contrast.
- Red/amber/green traffic and hazard semantics remain separate from brand styling. Existing red hazard indicators are preserved.
- Brand-accent buttons should use dark foreground text (the existing `--asphalt` foreground convention) rather than white text on pale turquoise.

## Validation
- Static token inspection and archive integrity check performed.
- Full frontend build, tests, live browser rendering, map-route contrast and accessibility audit were not run in this pass.
