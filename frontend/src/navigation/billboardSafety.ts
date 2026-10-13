import { BillboardRelevance } from './billboardIntelligence';
export interface BillboardSafetyInput { distanceToManeuverMeters: number | null; maneuverCritical: boolean; speedMps: number | null; }
export interface BillboardSafety { allowed: boolean; reason: 'clear'|'maneuver-critical'|'too-close'|'moving-too-fast'|'unknown'; confidence: number; }
export function assessBillboardSafety(input: BillboardSafetyInput): BillboardSafety {
  // If speed is unavailable, fail closed: the renderer must not guess that the
  // vehicle is parked. This is a display policy, not a claim about legal limits.
  if (input.speedMps == null || !Number.isFinite(input.speedMps) || input.speedMps < 0) return {allowed:false,reason:'unknown',confidence:.85};
  if (input.speedMps >= 8.33) return {allowed:false,reason:'moving-too-fast',confidence:.9};
  if (input.maneuverCritical && input.distanceToManeuverMeters != null && input.distanceToManeuverMeters < 120) return {allowed:false,reason:'maneuver-critical',confidence:.95};
  if (input.distanceToManeuverMeters != null && input.distanceToManeuverMeters < 35) return {allowed:false,reason:'too-close',confidence:.9};
  if (input.distanceToManeuverMeters == null) return {allowed:false,reason:'unknown',confidence:.6};
  return {allowed:true,reason:'clear',confidence:.8};
}
export function filterBillboardAttention(items: BillboardRelevance[], safety: BillboardSafety): BillboardRelevance[] { return safety.allowed ? items : []; }
