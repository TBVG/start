import { describe, expect, it } from 'vitest';
import { NavigationEngine } from './navigationEngine';

const rustDecision = {
  route_tracking: {
    next_maneuver_index: 0, next_maneuver_distance_meters: 90, maneuver_passed: false,
    matched_location: { lat: 0, lng: 0 }, progress_meters: 100, distance_from_route_meters: 2,
    confidence: 0.95, on_route: true, off_route: false, segment_index: 0,
    distance_remaining_meters: 900, destination_distance_meters: 900, arrived: false,
  },
  navigation_state: { phase: 'navigating', session_active: true },
  spatial_intelligence: {
    road_class: 'arterial', road_name: 'Rust Avenue', way_id: 42, lane_count: 3, one_way: true,
    speed_limit_kph: 50, maneuver: 'turn', maneuver_distance_meters: 90, next_maneuver: null,
    nearby_signals: 1, nearby_crossings: 0, nearby_stops: 0, nearby_reports: 0, nearby_traffic_vehicles: 0,
    hazard_intelligence: { level: 'none', nearby_critical_reports: 0, nearby_traffic_jams: 0, nearby_closed_lanes: 0, confidence: 0 },
    lane_intelligence: { current_lane_index: 1, recommended_lane_indices: [1], lane_alignment: 'aligned', lane_change_direction: 'stay', required_lane_changes: 0, confidence: 0.9 },
    intersection_intelligence: { complexity: 'simple', preparation_distance_meters: 120, confidence: 0.8, behavior: 'turn' },
    confidence: 0.9,
  },
  spatial_guidance: { action: 'prepare', confidence: 0.9, priority: 'elevated', reason: 'maneuver-ahead', target_speed_mps: null },
  driver_decision: { action: 'prepare', priority: 'elevated', confidence: 0.9, reason: 'maneuver-ahead', target_speed_mps: null, lane_change_direction: 'stay', target_lane_index: 1 },
};

describe('NavigationEngine Rust policy authority', () => {
  it('keeps the Rust decision authoritative across local observation refreshes', () => {
    const engine = new NavigationEngine();
    engine.applyRustPolicy(rustDecision);
    engine.setRoadIntelligence([], []);

    const snapshot = engine.snapshot();
    expect(snapshot.spatialIntelligence.roadName).toBe('Rust Avenue');
    expect(snapshot.spatialGuidance.reason).toBe('maneuver-ahead');
    expect(snapshot.driverDecision.action).toBe('prepare');
    expect(snapshot.rustRouteTracking?.nextManeuverIndex).toBe(0);
    expect(snapshot.state.phase).toBe('navigating');
  });

  it('falls back to local policy when Rust authority is explicitly disabled', () => {
    const engine = new NavigationEngine();
    engine.applyRustPolicy(rustDecision);
    engine.setRustPolicyActive(false);

    expect(engine.snapshot().spatialIntelligence.roadName).toBeNull();
  });
});
