import { Billboard, Location, Maneuver, ParkingLot } from '../types';
import { NavigationEngineSnapshot } from './navigationEngine';
import { rankBillboards } from './billboardIntelligence';
import { rankParkingLots } from './parkingIntelligence';

export interface ProductIntelligenceResponse {
  action: string;
  urgency: 'low' | 'medium' | 'high' | 'critical' | string;
  message: string;
  secondary_message: string | null;
  show_immersive_scene: boolean;
  scene_mode: 'map' | 'turn' | 'junction' | 'lane-preview' | 'hazard' | 'reacquire' | string;
  recommended_parking_id: string | null;
  recommended_commerce_id: string | null;
  camera_fusion: {
    enabled: boolean;
    map_camera_agreement: number | null;
    recommendation: string;
  };
  confidence: number;
  privacy: {
    raw_gps_retained: boolean;
    raw_camera_frames_retained: boolean;
    raw_camera_frames_uploaded: boolean;
    cloud_learning_required: boolean;
    telemetry_is_coarse: boolean;
  };
}

export function buildProductIntelligenceRequest(
  snapshot: NavigationEngineSnapshot,
  location: Location | null,
  maneuver: Maneuver | null,
  parkingLots: ParkingLot[],
  billboards: Billboard[],
  routeLocations: Location[],
) {
  // Only derived values leave the browser. The actual GPS coordinate is not
  // part of this payload; local scoring turns it into distances first.
  const rankedParking = rankParkingLots(parkingLots, location, 5, routeLocations);
  const rankedBillboards = rankBillboards(billboards, location, routeLocations).slice(0, 5);
  const rust = snapshot.rustRouteTracking;
  const lane = snapshot.currentLane;

  return {
    maneuver: maneuver ? {
      kind: maneuver.type,
      modifier: maneuver.modifier,
      distance_meters: rust?.nextManeuverDistanceMeters ?? snapshot.spatialIntelligence.maneuverDistanceMeters,
      complex: maneuver.is_complex,
    } : null,
    lane: lane ? {
      current_index: lane.laneIndex ?? null,
      target_index: snapshot.spatialIntelligence.laneIntelligence.recommendedLaneIndices[0] ?? null,
      confidence: lane.confidence ?? 0,
      alignment: snapshot.spatialIntelligence.laneIntelligence.laneAlignment,
      lane_count: maneuver?.lanes?.length ?? null,
    } : null,
    route: rust ? {
      distance_remaining_meters: rust.distanceRemainingMeters,
      confidence: rust.confidence,
      off_route: rust.offRoute,
    } : null,
    parking: rankedParking.map((p) => ({
      id: p.id,
      name: p.name,
      available_spaces: p.intelligence.availableSpaces,
      occupancy_ratio: p.intelligence.occupancyRatio,
      destination_proximity: p.intelligence.destinationProximityScore,
      distance_meters: p.intelligence.distanceMeters,
      confidence: p.intelligence.confidence,
    })),
    commerce: rankedBillboards.map((b) => ({
      id: b.billboardId,
      active: b.active,
      distance_meters: b.distanceMeters,
      route_proximity: b.routeProximityScore,
      attention_score: b.attentionScore,
    })),
    nearby_hazards: snapshot.worldContext.reportsNearby,
    nearby_traffic: snapshot.worldContext.trafficNearby,
  };
}

export interface CameraLaneObservation {
  detectedLaneIndex: number | null;
  laneCount: number | null;
  confidence: number;
}

/**
 * Privacy-first camera fusion adapter. It consumes semantic CV output only;
 * callers never need to pass a camera frame into navigation intelligence.
 */
export function fuseCameraLaneObservation(
  observation: CameraLaneObservation | null,
  mapLaneIndex: number | null,
): { agreement: number | null; trusted: boolean } {
  if (!observation || observation.detectedLaneIndex == null || mapLaneIndex == null) {
    return { agreement: null, trusted: false };
  }
  const delta = Math.abs(observation.detectedLaneIndex - mapLaneIndex);
  const agreement = delta === 0 ? 1 : delta === 1 ? 0.55 : 0.1;
  return { agreement, trusted: agreement >= 0.8 && observation.confidence >= 0.65 };
}

export const PRODUCT_PRIVACY_VERSION = 'streept-local-first-v1';
