import { describe, expect, it } from 'vitest';
import { buildProductIntelligenceRequest, fuseCameraLaneObservation } from './productIntelligence';

describe('product intelligence contracts', () => {
  it('never includes raw GPS in the copilot payload', () => {
    const snapshot = {
      rustRouteTracking: { nextManeuverIndex: 0, nextManeuverDistanceMeters: 120, maneuverPassed: false, progressMeters: 10, distanceFromRouteMeters: 2, confidence: .9, onRoute: true, offRoute: false, segmentIndex: 0, distanceRemainingMeters: 5000, destinationDistanceMeters: 5000, arrived: false },
      currentLane: { laneIndex: 1, confidence: .9, lateralMeters: 0, roadWidthMeters: 7 },
      spatialIntelligence: { laneIntelligence: { recommendedLaneIndices: [1], laneAlignment: 'aligned', confidence: .9 }, maneuverDistanceMeters: 120 },
      worldContext: { reportsNearby: 0, trafficNearby: 0 },
    } as any;
    const payload = buildProductIntelligenceRequest(snapshot, { lat: 40, lng: -74 }, null, [], [], []);
    expect(payload).not.toHaveProperty('location');
    expect(payload).not.toHaveProperty('lat');
    expect(payload).not.toHaveProperty('lng');
  });

  it('trusts camera only when it agrees strongly with the map', () => {
    expect(fuseCameraLaneObservation({ detectedLaneIndex: 2, laneCount: 4, confidence: .9 }, 2)).toEqual({ agreement: 1, trusted: true });
    expect(fuseCameraLaneObservation({ detectedLaneIndex: 4, laneCount: 5, confidence: .95 }, 1).trusted).toBe(false);
  });
});
