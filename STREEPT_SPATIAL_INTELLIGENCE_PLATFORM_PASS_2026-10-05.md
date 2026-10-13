# Streept Spatial Intelligence Platform Pass — 2026-10-05

This pass consolidates the product direction into the existing Rust-first navigation architecture.

## Implemented in this baseline

- Predictive driver copilot: a Rust `/api/navigation/product-intelligence` decision layer consumes only derived context and returns explainable action/urgency/scene decisions.
- Lane + junction intelligence: existing Rust navigation state remains authoritative; the copilot promotes lane preparation and complex-junction scenes when appropriate.
- Intelligent 3D: the copilot explicitly selects `map`, `turn`, `junction`, `lane-preview`, `hazard`, or `reacquire` presentation modes instead of treating 3D as a decorative map.
- Destination/parking intelligence: existing live parking ranking is fed into the Rust decision layer, including availability and destination proximity.
- Crowdsourced road intelligence: existing observation ledger/community aggregation remains local-first and is surfaced through the copilot context.
- Navigation-behavior learning: existing bounded on-device predictor remains the learning primitive; raw GPS is excluded from the observation ledger.
- Spatial commerce/billboards: existing relevance scoring is fed into the decision layer, but commerce is suppressed during high/critical navigation states.
- Camera/map fusion foundation: `cameraFusion.ts` accepts semantic lane observations only; no camera frame/video bytes enter navigation APIs.
- Privacy architecture: the product-intelligence API accepts no raw GPS coordinate, image, video, or account identifier. The response explicitly reports the privacy contract.

## Design rule

Safety/navigation always outranks parking, commerce, or ambient world information. A billboard can be useful only when it is route-relevant and navigation is low urgency.

## Next-stage capability

A native/on-device CV worker can later produce the semantic camera observation contract without changing the navigation API. A trained local model can also replace the deterministic copilot scoring functions without changing the frontend contract.
