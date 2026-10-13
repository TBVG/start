//! Driver-facing product intelligence assembled from the Rust navigation plane.
//!
//! This module deliberately contains no React/browser concerns and no raw GPS
//! storage. The browser sends only coarse, already-derived navigation context:
//! distances, lane state, maneuver state and bounded amenity candidates.
//!
//! The result is deterministic and explainable today. A future on-device model
//! can replace individual scoring functions without changing the API contract.

use serde::{Deserialize, Serialize};

fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.max(lo).min(hi) }

#[derive(Debug, Clone, Deserialize)]
pub struct CopilotRequest {
    pub maneuver: Option<ManeuverContext>,
    pub lane: Option<LaneContext>,
    pub route: Option<RouteContext>,
    #[serde(default)]
    pub parking: Vec<ParkingCandidate>,
    #[serde(default)]
    pub commerce: Vec<CommerceCandidate>,
    #[serde(default)]
    pub nearby_hazards: u32,
    #[serde(default)]
    pub nearby_traffic: u32,
    #[serde(default)]
    pub camera: Option<CameraObservation>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManeuverContext {
    pub kind: String,
    pub modifier: Option<String>,
    pub distance_meters: Option<f64>,
    pub complex: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LaneContext {
    pub current_index: Option<i32>,
    pub target_index: Option<i32>,
    pub confidence: f64,
    pub alignment: String,
    pub lane_count: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RouteContext {
    pub distance_remaining_meters: Option<f64>,
    pub confidence: f64,
    pub off_route: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ParkingCandidate {
    pub id: String,
    pub name: Option<String>,
    pub available_spaces: i32,
    pub occupancy_ratio: f64,
    pub destination_proximity: f64,
    pub distance_meters: Option<f64>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommerceCandidate {
    pub id: String,
    pub active: bool,
    pub distance_meters: Option<f64>,
    pub route_proximity: f64,
    pub attention_score: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CameraObservation {
    /// Camera-derived observations are ephemeral. The client sends only the
    /// semantic result, never frames, images or video bytes.
    pub lane_count: Option<u32>,
    pub detected_lane_index: Option<i32>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CopilotResponse {
    pub action: String,
    pub urgency: String,
    pub message: String,
    pub secondary_message: Option<String>,
    pub show_immersive_scene: bool,
    pub scene_mode: String,
    pub recommended_parking_id: Option<String>,
    pub recommended_commerce_id: Option<String>,
    pub camera_fusion: CameraFusionState,
    pub confidence: f64,
    pub privacy: PrivacyContract,
}

#[derive(Debug, Clone, Serialize)]
pub struct CameraFusionState {
    pub enabled: bool,
    pub map_camera_agreement: Option<f64>,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrivacyContract {
    pub raw_gps_retained: bool,
    pub raw_camera_frames_retained: bool,
    pub raw_camera_frames_uploaded: bool,
    pub cloud_learning_required: bool,
    pub telemetry_is_coarse: bool,
}

pub fn decide(req: CopilotRequest) -> CopilotResponse {
    let route_conf = req.route.as_ref().map(|r| clamp(r.confidence, 0.0, 1.0)).unwrap_or(0.5);
    let maneuver_distance = req.maneuver.as_ref().and_then(|m| m.distance_meters).unwrap_or(f64::INFINITY);
    let lane_problem = req.lane.as_ref().map(|l| l.alignment == "misaligned").unwrap_or(false);
    let hazard = req.nearby_hazards > 0;
    let off_route = req.route.as_ref().map(|r| r.off_route).unwrap_or(false);

    let (action, urgency, message, scene_mode, show_immersive) = if off_route {
        ("reacquire", "critical", "You are off route. Reacquiring the safest path.", "reacquire", true)
    } else if lane_problem && maneuver_distance <= 180.0 {
        ("change-lane", "high", "Move into the recommended lane for the next maneuver.", "lane-preview", true)
    } else if hazard && maneuver_distance <= 250.0 {
        ("slow", "high", "Hazard reported ahead. Slow down and prepare for the maneuver.", "hazard", true)
    } else if req.maneuver.as_ref().map(|m| m.complex).unwrap_or(false) && maneuver_distance <= 650.0 {
        ("prepare", "medium", "Complex junction ahead. Streept is preparing the road view.", "junction", true)
    } else if maneuver_distance <= 120.0 {
        ("turn", "medium", "Your maneuver is coming up.", "turn", true)
    } else {
        ("continue", "low", "Route is clear. Streept is watching the road ahead.", "map", false)
    };

    let recommended_parking_id = req.parking.iter()
        .filter(|p| p.available_spaces > 0)
        .max_by(|a, b| parking_score(a).partial_cmp(&parking_score(b)).unwrap_or(std::cmp::Ordering::Equal))
        .map(|p| p.id.clone());

    let recommended_commerce_id = if urgency == "low" {
        req.commerce.iter()
            .filter(|c| c.active && c.route_proximity >= 0.55)
            .max_by(|a, b| commerce_score(a).partial_cmp(&commerce_score(b)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|c| c.id.clone())
    } else { None };

    let parking_message = recommended_parking_id.as_ref().and_then(|id| {
        req.parking.iter().find(|p| &p.id == id).map(|p| {
            let label = p.name.as_deref().unwrap_or("parking");
            format!("{} has about {} spaces likely available.", label, p.available_spaces)
        })
    });

    let camera_fusion = camera_fusion(req.camera.as_ref(), req.lane.as_ref());
    let secondary_message = if let Some(m) = parking_message {
        Some(m)
    } else if camera_fusion.enabled {
        Some(camera_fusion.recommendation.clone())
    } else {
        None
    };

    let confidence = clamp(
        0.45 * route_conf
            + 0.25 * req.lane.as_ref().map(|l| clamp(l.confidence, 0.0, 1.0)).unwrap_or(0.35)
            + 0.15 * req.parking.first().map(|p| clamp(p.confidence, 0.0, 1.0)).unwrap_or(0.0)
            + 0.15 * camera_fusion.map_camera_agreement.unwrap_or(0.5),
        0.0,
        1.0,
    );

    CopilotResponse {
        action: action.into(),
        urgency: urgency.into(),
        message: message.into(),
        secondary_message,
        show_immersive_scene: show_immersive,
        scene_mode: scene_mode.into(),
        recommended_parking_id,
        recommended_commerce_id,
        camera_fusion,
        confidence,
        privacy: PrivacyContract {
            raw_gps_retained: false,
            raw_camera_frames_retained: false,
            raw_camera_frames_uploaded: false,
            cloud_learning_required: false,
            telemetry_is_coarse: true,
        },
    }
}

fn parking_score(p: &ParkingCandidate) -> f64 {
    let availability = if p.available_spaces > 0 { 1.0 } else { 0.0 };
    availability * 0.30
        + clamp(p.destination_proximity, 0.0, 1.0) * 0.45
        + clamp(p.confidence, 0.0, 1.0) * 0.15
        + clamp(1.0 - p.occupancy_ratio, 0.0, 1.0) * 0.10
}

fn commerce_score(c: &CommerceCandidate) -> f64 {
    clamp(c.route_proximity, 0.0, 1.0) * 0.55
        + clamp(c.attention_score, 0.0, 1.0) * 0.45
}

fn camera_fusion(camera: Option<&CameraObservation>, lane: Option<&LaneContext>) -> CameraFusionState {
    let Some(camera) = camera else {
        return CameraFusionState { enabled: false, map_camera_agreement: None, recommendation: "Camera fusion is optional and can run entirely on-device.".into() };
    };
    let map_index = lane.and_then(|l| l.current_index);
    let agreement = match (map_index, camera.detected_lane_index) {
        (Some(a), Some(b)) => Some(if a == b { 1.0 } else if (a - b).abs() == 1 { 0.55 } else { 0.1 }),
        _ => None,
    };
    let confidence = clamp(camera.confidence, 0.0, 1.0);
    let recommendation = match agreement {
        Some(v) if v >= 0.8 && confidence >= 0.65 => "Camera and map agree on the current lane.".into(),
        Some(v) if v < 0.6 => "Camera and map disagree; keep guidance conservative until confidence improves.".into(),
        _ => "Camera observation is available; Streept will use it only when confidence is sufficient.".into(),
    };
    CameraFusionState { enabled: confidence >= 0.4, map_camera_agreement: agreement, recommendation }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complex_maneuver_promotes_immersive_scene() {
        let out = decide(CopilotRequest {
            maneuver: Some(ManeuverContext { kind: "turn".into(), modifier: Some("right".into()), distance_meters: Some(300.0), complex: true }),
            lane: None, route: Some(RouteContext { distance_remaining_meters: Some(5000.0), confidence: 0.9, off_route: false }),
            parking: vec![], commerce: vec![], nearby_hazards: 0, nearby_traffic: 0, camera: None,
        });
        assert!(out.show_immersive_scene);
        assert_eq!(out.scene_mode, "junction");
    }

    #[test]
    fn commerce_is_suppressed_during_critical_navigation() {
        let out = decide(CopilotRequest {
            maneuver: Some(ManeuverContext { kind: "turn".into(), modifier: Some("left".into()), distance_meters: Some(80.0), complex: false }),
            lane: Some(LaneContext { current_index: Some(0), target_index: Some(1), confidence: 0.9, alignment: "misaligned".into(), lane_count: Some(3) }),
            route: Some(RouteContext { distance_remaining_meters: Some(1000.0), confidence: 0.9, off_route: false }),
            parking: vec![], commerce: vec![CommerceCandidate { id: "b1".into(), active: true, distance_meters: Some(50.0), route_proximity: 1.0, attention_score: 1.0 }],
            nearby_hazards: 0, nearby_traffic: 0, camera: None,
        });
        assert!(out.recommended_commerce_id.is_none());
    }
}
