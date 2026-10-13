/** Semantic camera observations only. Raw frames never enter this interface. */
export interface CameraSemanticObservation {
  detectedLaneIndex: number | null;
  laneCount: number | null;
  roadEdgeConfidence: number;
  signHints: string[];
  observedAt: number;
}

export interface CameraFusionDecision {
  trusted: boolean;
  agreement: number | null;
  reason: string;
}

export function fuseCameraWithMap(
  observation: CameraSemanticObservation | null,
  mapLaneIndex: number | null,
): CameraFusionDecision {
  if (!observation || mapLaneIndex == null || observation.detectedLaneIndex == null) {
    return { trusted: false, agreement: null, reason: 'Insufficient semantic camera or map lane data.' };
  }
  const delta = Math.abs(observation.detectedLaneIndex - mapLaneIndex);
  const agreement = delta === 0 ? 1 : delta === 1 ? 0.55 : 0.1;
  const trusted = agreement >= 0.8 && observation.roadEdgeConfidence >= 0.65;
  return { trusted, agreement, reason: trusted ? 'Camera and map agree.' : 'Camera/map disagreement is treated conservatively.' };
}

/**
 * Deliberately refuses to accept frame bytes. This helper is the contract
 * boundary a future local CV worker should call after processing video.
 */
export function semanticCameraObservationFromLocalWorker(input: Omit<CameraSemanticObservation, 'observedAt'>): CameraSemanticObservation {
  return { ...input, observedAt: Date.now() };
}

export const CAMERA_PRIVACY_POLICY = Object.freeze({
  rawFramesStored: false,
  rawFramesUploaded: false,
  semanticObservationsUploaded: false,
  processingTarget: 'device',
});
