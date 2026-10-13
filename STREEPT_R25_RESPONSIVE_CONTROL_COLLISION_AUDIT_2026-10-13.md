# Streept R25 — Responsive Control Collision Audit

## Change
Extended `frontend/tests/e2e/responsive-layout.spec.ts` to detect substantial overlaps between independently positioned visible controls (buttons, inputs, selects, and role=button elements), in addition to existing viewport overflow, off-screen control, and floating-panel collision checks. The report includes both controls' classes/text and overlap percentage in the attached JSON audit.

## Coverage
The existing six viewports remain: desktop 1440×900, small laptop 1024×700, tablet portrait 768×1024, phone portrait 390×844, small phone 320×640, and phone landscape 844×390. Screenshots and JSON layout audits are retained for each run.

## Verification performed
- `python scripts/navigation-regression-check.py` — PASS.
- `python browser_css_smoke.py` — PASS (fixture-level CSS smoke test).
- Playwright suite — NOT RUN; requires the app at `http://localhost:3000` and installed frontend dependencies.
- Full frontend build — NOT RUN; dependency installation remains unresolved in this environment.

This adds detection coverage; it does not claim the live app currently passes the new checks.
