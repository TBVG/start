# Streept R13 — Rust-first navigation intelligence pass (2026-10-10)

## Scope completed in this code pass

This pass hardens five connected areas before the next product phase:

1. **GPS and route decisions:** retained the persistent Rust navigation-session design and added request-side work bounds to prevent oversized community-report and traffic payloads from multiplying route-analysis cost.
2. **Route-risk quality:** invalid report lifetimes now contribute no hazard penalty. Previously a non-positive TTL was treated as weak-but-valid evidence. Learned road difficulty now merges multiple evidence windows per OSM way using observation-weighted scores, rejects non-finite evidence, and counts each route way once.
3. **Lane guidance and uncertainty:** retained confidence-aware Rust lane policy and the existing client lane-change reachability/staging gates; this pass does not claim lane-level accuracy without map-data and GPS validation.
4. **Complex intersections and driver attention:** kept Rust as the decision source for complex maneuvers and strengthened the presentation safety gate so billboard content is hidden when speed is at ordinary road speed or when speed is unknown/invalid.
5. **Reports, parking, offline and commerce integration:** retained the existing local-first, persistent report queue, bounded map-tile cache, route-wide tile prefetch, conservative parking estimates, and HTTP(S)-only billboard URLs. This pass does not claim complete offline routing or a payment-backed ad marketplace.

## Files changed

- `backend/src/navigation/route_decision.rs`
  - Invalid/expired report lifetimes no longer receive an artificial 0.2 freshness score.
  - Route risk work examines at most 512 reports per analysis.
  - Learned road evidence merges multiple records per OSM way, weights by observations, ignores non-finite values, and avoids duplicate-way counting.
  - Added a regression test for invalid report expiry.
- `backend/src/navigation/runtime.rs`
  - Nearby traffic/report analysis is bounded (2,048 vehicles and 512 reports).
- `frontend/src/navigation/billboardSafety.ts`
  - Billboard display fails closed if vehicle speed is missing or invalid and suppresses billboards above 8.33 m/s (~30 km/h), in addition to existing maneuver-distance guards.
- `frontend/src/components/ImmersiveTurnView.tsx`
  - Passes the actual speed value to the safety policy instead of converting missing speed to zero.
- `frontend/src/navigation/billboardSafety.test.ts`
  - Added checks for high-speed and unknown-speed suppression.

## What remains unproven

No code-only pass can establish realistic 3D visual quality, lane-level accuracy, GPS behavior, or instant perceived latency. Those require the final browser/GPS/Docker verification step with a functioning toolchain and representative map data. Full offline route computation, arbitrary-area offline coverage, and a payment-backed billboard marketplace remain out of scope for this pass.
