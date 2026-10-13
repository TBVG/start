# Streept R12 — Consolidated completion pass (2026-10-09)

This pass continues from R11. The owner asked for as much implementation work as possible before making testing the final step, so this pass prioritizes runtime correctness, bounded resource use, cancellation, and offline behavior. No full frontend test suite, Rust build/test, Docker build, or live browser/GPS run is claimed here.

## Implemented in this pass

- **Rust navigation request cancellation:** fixed the shared fetch timeout helper so a request's owning `AbortController` is honored whether passed through `RequestInit.signal` (session start/context) or the explicit parent-signal argument (step). Stop/replaced sessions can now actually cancel their pending fetches rather than only invalidating their results.
- **Offline tile/runtime cache bounds:** service-worker cache writes now have entry caps (420 map tiles and 160 runtime resources), preventing unbounded growth during long use. The cache name remains aligned with route prefetch (`streept-map-tiles-v3`).
- **Service-worker lifetime correctness:** stale-while-revalidate network refreshes are created and registered with `waitUntil` synchronously in the fetch event handler. This avoids attempting to extend the service-worker event lifetime after an asynchronous cache lookup.
- **Offline preparation latency:** immersive scene preparation now uses up to four concurrent workers rather than serially awaiting every scene fetch. One missing scene no longer prevents other scenes from being persisted; the route is retained even when some scene tiles fail.
- **Existing R11 protections retained:** pending community reports persist and are not silently evicted, stale queued reports are not replayed as fresh incidents, billboard URLs are restricted to HTTP(S), and parking occupancy remains explicitly estimated rather than guaranteed.

## Deliberate limits

- Offline caching does not guarantee full offline route calculation, arbitrary-area map coverage, or network-free rerouting.
- Lane-level guidance still depends on source-map tags and GPS quality; uncertain lanes must not be presented as certain.
- Billboard purchase remains a beta inventory flow, not a payment-backed ad marketplace.
- The changes above are code changes, not a claim of end-to-end correctness. Frontend build/tests, Cargo tests, Docker integration, and real browser/GPS verification remain the final verification step.
