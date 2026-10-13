# Streept — Rust Navigation Core Finalization (2026-10-02)

## Authority model

The persistent Rust navigation session is the authoritative source for live navigation state after its first successful decision. It owns:

- route projection and monotonic route progress
- distance from the route and off-route classification
- remaining route/destination distance and arrival state
- upcoming maneuver index and distance
- maneuver completion state
- navigation lifecycle (`idle`, `navigating`, `rerouting`, `arrived`)
- spatial intelligence, guidance, hazards, lane policy, intersection policy
- driver-facing navigation decisions

The browser remains responsible for GPS/device APIs, rendering, voice, UI state presentation, network/routing-provider adapters, and resilience when Rust is unavailable.

## Instant-first behavior

The route and scene topology are installed into Rust once per navigation session. Live observations are small and latest-wins. Rust decisions never block the UI; local matching/policy is retained only as a startup or backend-unavailable fallback.

## Maneuver authority

Rust projects maneuver locations onto the route and returns the next maneuver index and remaining distance. The browser uses those values for turn-trigger presentation instead of independently advancing the maneuver index after Rust authority is active.

## Rerouting authority

Rust owns off-route classification. The browser only performs the external route-provider request after Rust indicates the route is no longer valid and GPS/network safety gates allow a reroute.

## Regression coverage

Rust tests cover maneuver progression/completion, route progress monotonicity, off-route detection, upcoming maneuver guidance, and critical hazard escalation. Frontend tests cover preservation of Rust authority across local refreshes and explicit fallback behavior.
