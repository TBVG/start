# Streept Product Intelligence Complete — 2026-10-05

## Product layer delivered

The existing Streept navigation engine already contained the lower-level building blocks for road intelligence, predictive junctions, lane planning, immersive scenes, parking ranking, billboard relevance, community observations, and on-device learning. This pass connects those capabilities into one driver-facing Rust decision contract.

### Driver copilot
`POST /api/navigation/product-intelligence`

The Rust decision layer now chooses between:
- continue
- prepare
- turn
- change-lane
- slow
- reacquire

It also selects an immersive scene mode and returns an explainable driver message.

### Intelligent 3D
3D is now treated as a decision output rather than a decorative map. The Rust contract can request:
- turn
- junction
- lane-preview
- hazard
- reacquire
- map-only

### Parking
Existing destination-aware parking ranking is supplied to Rust, allowing the copilot to select a likely useful lot without claiming a reservation.

### Spatial commerce
Existing billboard relevance is supplied to Rust. Commerce is explicitly suppressed while navigation urgency is medium/high/critical, preventing advertising from competing with driving instructions.

### Community learning
Existing coarse maneuver outcomes, lane alignment, hazards and road aggregates remain the learning signal. The observation ledger excludes raw GPS traces and account identifiers.

### Camera/map fusion
A semantic-only camera contract is now defined. Future local computer vision can output lane/sign semantics without passing camera frames through the navigation backend.

### Privacy
The product-intelligence request contains no raw GPS coordinate, camera frame, image, video or account identifier. The Rust response exposes the privacy contract so the UI can communicate the operating model honestly.

## What is deliberately not faked

There is no fabricated computer-vision model, no synthetic traffic feed, no invented parking occupancy, and no claim that a billboard is useful merely because it is nearby. Those systems consume real observations/providers when available.
