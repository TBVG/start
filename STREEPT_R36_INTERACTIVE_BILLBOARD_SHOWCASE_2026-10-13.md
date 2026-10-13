# Streept R36 — Interactive Billboard Showcase

## Implemented in this pass

- Billboard markers are selectable; marker popups show the placement format, clearly illustrative demo rate/reach, data/demo status, and an action to open Advertising Studio for that placement.
- Enabling the Billboards map layer recenters the map near the current location at a useful zoom level.
- Advertising Studio contains selectable inventory cards, format filtering, selected-placement details, campaign start date and duration controls, and a live illustrative price estimate.
- Users can enter a business name and headline, optionally select a local creative image (PNG/JPEG/WebP, max 3 MB), and preview the creative.
- Campaign drafts can be saved to and loaded from this browser's local storage. They are not sent to the backend.
- Demo placements, pricing, and reach are explicitly labelled illustrative. No actual inventory, owner permissions, availability, booking, payment, publication, or live analytics are claimed.
- Compose PostgreSQL host port defaults to 5434 to avoid the earlier collision with R34's 5433 mapping. The backend still uses the internal `postgres:5432` address.

## Verification

- Source edits and archive structure checked.
- Full frontend dependency installation/build could not be completed in this environment because `npm install` timed out. Run `docker compose up --build` on the user's machine to verify the full Docker build.
