# Streept Rust Navigation Core Migration — 2026-10-02

## Purpose
Move live navigation authority out of browser-side TypeScript while preserving a resilient local fallback when the Rust backend is unavailable.

## Rust now owns
- route projection/matching for the live session
- monotonic route progress
- lateral distance and route confidence
- on-route/off-route classification
- remaining route distance and destination proximity
- arrival detection
- navigation phase (`navigating`, `rerouting`, `arrived`)
- driver-facing spatial policy already established by the Rust authority pass

## TypeScript remains responsible for
- browser GPS/device APIs and motion sensors
- rendering and React state presentation
- local resilience while Rust is unavailable
- requesting a reroute from the routing provider after Rust identifies off-route state
- scene/Cesium presentation and voice output

## Runtime contract
The persistent Rust navigation session receives route/scene topology once. Subsequent observations contain changing location, heading, speed, lane, traffic and report evidence. Rust returns route tracking plus navigation state and driver policy in one response.

The frontend applies that result to its framework-neutral navigation engine. Once a Rust result exists, the UI's off-route/progress decisions use Rust tracking rather than independently recomputing those decisions.

## Compatibility
The TypeScript matcher remains as a resilience fallback during backend unavailability and during the short startup window before the first Rust decision arrives. It is not the authoritative live navigation source after Rust takes ownership.

## Verification
The migration includes a Rust regression test covering route progress monotonicity and off-route classification. Full Cargo/frontend execution is intentionally deferred to the user's local/GitHub testing pass.
