import { describe, expect, it } from 'vitest';
import { NavigationEngine } from './navigationEngine';

const route = {
  segments: [{ coords: [{ lat: 0, lng: 0 }, { lat: 0, lng: 0.01 }] }],
  maneuvers: [],
  distance_meters: 1000,
  duration_seconds: 60,
} as any;

describe('Rust navigation authority hardening', () => {
  it('keeps raw GPS separate from the snapped route match', () => {
    const engine = new NavigationEngine({ now: () => 1_000 });
    engine.setRoute(route);
    engine.dispatch({ type: 'PLAN', hasRoute: true });
    engine.dispatch({ type: 'START_NAVIGATION', hasRoute: true });
    engine.acceptGpsFix({ location: { lat: 0.0001, lng: 0.004 }, timestampMs: 1_000, accuracyMeters: 5 });
    const snapshot = engine.snapshot();
    expect(snapshot.rawLocation).toEqual({ lat: 0.0001, lng: 0.004 });
    expect(snapshot.matched?.location).not.toEqual(snapshot.rawLocation);
  });

  it('can immediately clear stale Rust authority and resume local policy', () => {
    const engine = new NavigationEngine({ now: () => 1_000 });
    engine.setRoute(route);
    engine.dispatch({ type: 'PLAN', hasRoute: true });
    engine.dispatch({ type: 'START_NAVIGATION', hasRoute: true });
    engine.setRustPolicyActive(true);
    engine.clearRustPolicy();
    expect(engine.snapshot().rustRouteTracking).toBeNull();
  });
});
