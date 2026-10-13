# Streept R29 — actual control layout and routing-provider pass

## Changes
- Control rail rules now apply during trip planning as well as active driving; previous fixes were scoped to `.is-driving`, which explains why the screenshot could remain broken before navigation started.
- Report button has a fixed, centered label layout and is anchored independently from the turn-by-turn/AR card.
- Turn-by-turn card is constrained to the viewport with internal scrolling; its AR action is explicitly laid out when the existing destination/active-maneuver condition renders it.
- Routing provider requests are attempted concurrently. The first provider that returns parseable OSRM route geometry wins, instead of waiting for a slow primary provider before trying fallback. Failed providers log their status/error for diagnosis.

## Checks run
- `python scripts/navigation-regression-check.py` — PASS
- `python browser_css_smoke.py` — PASS (fixture/static smoke only; not a live screenshot audit)
- `bash scripts/verify-navigation-core.sh` — PASS
- `bash scripts/verify-final.sh` — PASS
- Full frontend build, Rust compile/test, live browser QA, and real external route request — NOT RUN in this environment (Cargo and frontend dependencies unavailable).

## Important limitation
This pass improves fallback latency and corrects the selector scope that left trip-planning controls on legacy CSS, but it does not prove external routing is reachable. If both public providers are unreachable from the user's network, backend logs are still needed to identify the exact upstream failure.
