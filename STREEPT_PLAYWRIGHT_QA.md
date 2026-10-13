# Streept Playwright QA harness

This adds a free, local browser smoke-test harness. It does **not** modify app behavior or automatically edit source code.

## Prerequisites
- Node.js 22.x (the frontend package declares `>=22 <23`)
- Docker Desktop, if using the project's normal Docker stack
- Internet access for the first npm/browser installation

## Run it on Windows PowerShell
1. Extract the ZIP.
2. Open PowerShell in the extracted `streept-r14-work` project root.
3. Start Streept in that terminal:

   ```powershell
   docker compose up --build
   ```

   Wait until the frontend is available at `http://localhost:3000`. Keep this terminal open.

4. Open a **second** PowerShell terminal and run:

   ```powershell
   cd frontend
   npm install
   npx playwright install chromium
   npm run test:e2e
   ```

5. Open the HTML report:

   ```powershell
   npm run test:e2e:report
   ```

## Evidence generated
- `frontend/playwright-report/` — HTML report
- `frontend/test-results/` — screenshots, trace/video on failure, and attached JSON diagnostics
- Console output — `STREEPT_DIAGNOSTICS` lists uncaught browser errors, console errors, failed network requests, and HTTP 5xx responses

## Test a different URL

PowerShell example:

```powershell
$env:STREEPT_BASE_URL = 'http://localhost:3000'
npm run test:e2e
```

## How to interpret the results
- A failing uncaught-JavaScript-error assertion is a browser-side failure to investigate.
- A failed `/health` test points to the frontend health endpoint/container or URL setup.
- `502`/`503`/`504` entries in `streept-diagnostics.json` are confirmed HTTP responses. They can originate from Streept's backend or an external provider; use the request URL and Docker backend logs to classify them before changing code.
- `requestfailed` records transport failures such as DNS, offline state, or a dropped connection. These are not the same as HTTP 5xx responses.
- This is an initial smoke suite, **not exhaustive product testing**. It does not yet automate GPS permission, route creation, rerouting, offline behavior, or Start/Stop Navigation because those flows need deterministic fixtures and more targeted selectors.

## Limits
The ZIP was inspected and the new files/package metadata were validated, but the app was not launched in a real browser as part of packaging. No passing runtime result is claimed. Run the commands above locally and share `frontend/playwright-report/` or the diagnostics JSON for analysis.


## Responsive layout regression suite (R19)

Run `npm run test:e2e -- tests/e2e/responsive-layout.spec.ts` from `frontend/` while the Docker stack is available. The suite checks desktop, laptop, tablet portrait, phone portrait (including 320px width), and phone landscape. It attaches viewport screenshots and JSON diagnostics for document overflow, visible controls outside the viewport, and severe floating-panel collisions.
