# Streept R11 — Feature Completion Pass (2026-10-09)

This pass focuses on feature areas 2–6 requested by the owner: lane guidance, community reports, parking intelligence, billboard safety/interaction, and offline resilience. No application tests, dependency install, Cargo build, Docker build, or browser/GPS run was performed, per the owner's instruction not to test yet.

## Changes made

- **Lane guidance:** retained the existing route-aware lane graph, lane reachability, staged lane changes, traffic-aware reachability and voice guidance pipeline. This pass avoids inventing lane-level certainty when source map data is incomplete; end-to-end lane accuracy remains unverified.
- **Community reports:** pending reports now rehydrate as local optimistic markers after a reload, so an offline report is not silently invisible after the app is reopened. The IndexedDB queue no longer silently evicts the oldest unsent report when full; it returns a clear failure to the caller rather than losing a report. Reports older than their 30-minute validity window are discarded rather than submitted as stale incidents when connectivity returns. Server idempotency from R10 is retained.
- **Parking intelligence:** made the displayed confidence more conservative. Reported capacity/occupancy is not treated as ground truth; sane capacity inputs and available location evidence influence confidence separately from the availability label. This is still an estimate, not a guaranteed-space reservation system.
- **Billboards:** validate both image and destination URLs to allow only `http:` and `https:`; unsafe schemes such as `javascript:` and `data:` are rejected. Billboard clicks open the destination synchronously inside the user gesture, then update click analytics asynchronously so the click does not wait on the network or lose the popup to browser blocking.
- **Offline resilience:** aligned the route tile-prefetch cache name with the active service-worker map-tile cache. Previously the prefetch helper wrote to `streept-map-tiles-v1` while the service worker read `streept-map-tiles-v3`, so prefetched tiles were not shared with the offline runtime cache.

## Not claimed as complete

- Lane-level guidance depends on the quality/coverage of OpenStreetMap lane tags and the live GPS fix; it is not universally lane-accurate.
- Parking occupancy can be stale or sparse and must be presented as reported/estimated availability, not a guarantee.
- Billboard purchase is still a free-beta inventory flow, not a production ad marketplace or payment system.
- Cached route tiles and saved routes/scenes improve resilience but do not constitute full offline routing, full-area map coverage, or guaranteed rerouting without a network.
- None of the changes above have been validated with a frontend build, Rust tests, Docker, or live browser/GPS usage in this pass.
