//! Rust-owned spatial navigation decision runtime.
//!
//! This module is deliberately renderer-agnostic. It accepts the current
//! navigation evidence and returns the physical context, guidance policy and
//! driver-facing decision. React/Cesium/Leaflet do not participate in these
//! decisions.

use serde::{Deserialize, Serialize};

use crate::models::{Location, Maneuver, Route3DHighlight, SceneContext, SceneRoad};
use super::geometry::point_to_polyline_distance_meters;
use crate::spatial_graph::SpatialGraphContext;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationDecisionRequest {
    pub location: Option<Location>,
    pub route: Option<Route3DHighlight>,
    pub scene: Option<SceneContext>,
    pub current_way_id: Option<i64>,
    #[serde(default)]
    pub next_way_id: Option<i64>,
    pub current_lane_index: Option<i32>,
    #[serde(default)]
    pub reports: Vec<NavigationReportInput>,
    #[serde(default)]
    pub traffic_vehicles: Vec<TrafficVehicleInput>,
    pub speed_mps: Option<f64>,
    pub heading_degrees: Option<f64>,
    #[serde(default)]
    pub route_reacquire: bool,
    #[serde(default)]
    pub restriction_prohibited: bool,
    #[serde(default)]
    pub restriction_confidence: f64,
    /// Stateful sessions pass their previous route progress so maneuver selection
    /// and off-route decisions use the same monotonic cursor.
    #[serde(default)]
    pub previous_progress_meters: Option<f64>,
    #[serde(default)]
    pub spatial_graph: Option<SpatialGraphContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationReportInput {
    pub location: Location,
    #[serde(rename = "type")]
    pub report_type: String,
    pub confidence: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficVehicleInput {
    pub location: Location,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustHazardIntelligence {
    pub level: String,
    pub nearby_critical_reports: usize,
    pub nearby_traffic_jams: usize,
    pub nearby_closed_lanes: usize,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustLaneIntelligence {
    pub current_lane_index: Option<i32>,
    pub recommended_lane_indices: Vec<i32>,
    pub lane_alignment: String,
    pub lane_change_direction: String,
    pub required_lane_changes: i32,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustIntersectionIntelligence {
    pub complexity: String,
    pub preparation_distance_meters: f64,
    pub confidence: f64,
    pub behavior: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustSpatialIntelligence {
    pub road_class: String,
    pub road_name: Option<String>,
    pub way_id: Option<i64>,
    pub lane_count: Option<i32>,
    pub one_way: Option<bool>,
    pub speed_limit_kph: Option<f64>,
    pub maneuver: String,
    pub maneuver_distance_meters: Option<f64>,
    pub next_maneuver: Option<Maneuver>,
    pub nearby_signals: usize,
    pub nearby_crossings: usize,
    pub nearby_stops: usize,
    pub nearby_reports: usize,
    pub nearby_traffic_vehicles: usize,
    pub hazard_intelligence: RustHazardIntelligence,
    pub lane_intelligence: RustLaneIntelligence,
    pub intersection_intelligence: RustIntersectionIntelligence,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustSpatialGuidance {
    pub action: String,
    pub confidence: f64,
    pub priority: String,
    pub reason: String,
    pub target_speed_mps: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustDriverDecision {
    pub action: String,
    pub priority: String,
    pub confidence: f64,
    pub reason: String,
    pub target_speed_mps: Option<f64>,
    pub lane_change_direction: String,
    pub target_lane_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustRouteTracking {
    pub next_maneuver_index: Option<usize>,
    pub next_maneuver_distance_meters: Option<f64>,
    pub maneuver_passed: bool,
    pub matched_location: Option<Location>,
    pub progress_meters: f64,
    pub distance_from_route_meters: f64,
    pub confidence: f64,
    pub on_route: bool,
    pub off_route: bool,
    pub segment_index: Option<usize>,
    pub distance_remaining_meters: Option<f64>,
    pub destination_distance_meters: Option<f64>,
    pub arrived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustNavigationState {
    pub phase: String,
    pub session_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationDecisionResponse {
    pub spatial_intelligence: RustSpatialIntelligence,
    pub spatial_guidance: RustSpatialGuidance,
    pub driver_decision: RustDriverDecision,
    pub route_tracking: RustRouteTracking,
    pub navigation_state: RustNavigationState,
}

fn clamp01(value: f64) -> f64 { value.max(0.0).min(1.0) }

fn route_tracking(route: Option<&Route3DHighlight>, location: Option<Location>, previous_progress_meters: Option<f64>) -> RustRouteTracking {
    let Some(route) = route else {
        return RustRouteTracking { next_maneuver_index: None, next_maneuver_distance_meters: None, maneuver_passed: false, matched_location: location, progress_meters: 0.0, distance_from_route_meters: 999999.0, confidence: 0.0, on_route: false, off_route: true, segment_index: None, distance_remaining_meters: None, destination_distance_meters: None, arrived: false };
    };
    let polyline = route_polyline(route);
    let Some(location) = location else {
        return RustRouteTracking { next_maneuver_index: None, next_maneuver_distance_meters: None, maneuver_passed: false, matched_location: None, progress_meters: previous_progress_meters.unwrap_or(0.0), distance_from_route_meters: 999999.0, confidence: 0.0, on_route: false, off_route: true, segment_index: None, distance_remaining_meters: route.distance_meters, destination_distance_meters: None, arrived: false };
    };
    let Some(projection) = super::geometry::project_onto_polyline(&location, &polyline) else {
        return RustRouteTracking { next_maneuver_index: None, next_maneuver_distance_meters: None, maneuver_passed: false, matched_location: Some(location), progress_meters: previous_progress_meters.unwrap_or(0.0), distance_from_route_meters: 999999.0, confidence: 0.0, on_route: false, off_route: true, segment_index: None, distance_remaining_meters: route.distance_meters, destination_distance_meters: None, arrived: false };
    };
    let progress = match previous_progress_meters {
        Some(previous) => projection.distance_along_meters.max(previous),
        None => projection.distance_along_meters,
    };
    let total = route.distance_meters.unwrap_or_else(|| polyline.windows(2).map(|pair| pair[0].distance_meters(&pair[1])).sum());
    let destination = polyline.last().copied();
    let destination_distance = destination.map(|point| location.distance_meters(&point));
    let lateral_confidence = clamp01(1.0 - projection.distance_from_line_meters / 70.0);
    let on_route = projection.distance_from_line_meters <= 65.0 && lateral_confidence >= 0.3;
    // Being close to the destination is not enough: a parallel road, parking
    // lot, or nearby street can be within 35m while still off the route.
    let arrived = on_route && destination_distance.map(|distance| distance <= 35.0).unwrap_or(false);
    let (next_maneuver_index, next_maneuver_distance_meters, maneuver_passed) = next_maneuver_state(route, progress);
    let snapped = if lateral_confidence >= 0.3 {
        let a = polyline[projection.segment_index];
        let b = polyline[(projection.segment_index + 1).min(polyline.len() - 1)];
        let before = polyline[..projection.segment_index].windows(2).map(|pair| pair[0].distance_meters(&pair[1])).sum::<f64>();
        let segment_len = a.distance_meters(&b).max(0.001);
        let local = ((progress - before) / segment_len).clamp(0.0, 1.0);
        Some(Location { lat: a.lat + (b.lat - a.lat) * local, lng: a.lng + (b.lng - a.lng) * local })
    } else { Some(location) };
    RustRouteTracking { next_maneuver_index, next_maneuver_distance_meters, maneuver_passed, matched_location: snapped, progress_meters: progress, distance_from_route_meters: projection.distance_from_line_meters, confidence: lateral_confidence, on_route, off_route: !on_route && !arrived, segment_index: Some(projection.segment_index), distance_remaining_meters: Some((total - progress).max(0.0)), destination_distance_meters: destination_distance, arrived }
}



fn next_maneuver_state(route: &Route3DHighlight, progress_meters: f64) -> (Option<usize>, Option<f64>, bool) {
    let polyline = route_polyline(route);
    if polyline.len() < 2 || route.maneuvers.is_empty() {
        return (None, None, false);
    }
    let next = route.maneuvers.iter().enumerate().find_map(|(index, maneuver)| {
        let projection = super::geometry::project_onto_polyline(&maneuver.location, &polyline)?;
        (projection.distance_along_meters >= progress_meters - 8.0).then_some((index, projection.distance_along_meters))
    });
    match next {
        Some((index, distance)) => (Some(index), Some((distance - progress_meters).max(0.0)), false),
        None => (None, None, true),
    }
}

fn classify_road(highway: Option<&str>) -> &'static str {
    match highway {
        Some("motorway" | "motorway_link" | "trunk" | "trunk_link") => "highway",
        Some("primary" | "primary_link" | "secondary" | "secondary_link" | "tertiary" | "tertiary_link") => "arterial",
        Some(_) => "local",
        None => "unknown",
    }
}

fn parse_speed(value: Option<&str>) -> Option<f64> {
    let value = value?.trim();
    let mut number = String::new();
    let mut seen = false;
    for ch in value.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            number.push(ch);
            seen = true;
        } else if seen { break; }
    }
    let mut speed = number.parse::<f64>().ok()?;
    if value.to_ascii_lowercase().contains("mph") { speed *= 1.609344; }
    if speed > 0.0 { Some(speed) } else { None }
}

fn route_polyline(route: &Route3DHighlight) -> Vec<Location> {
    route.segments.iter().flat_map(|segment| segment.coords.iter().map(|point| Location { lat: point.lat, lng: point.lng })).collect()
}

fn next_maneuver_at_progress(route: Option<&Route3DHighlight>, progress_meters: f64) -> Option<(Maneuver, f64)> {
    let route = route?;
    let polyline = route_polyline(route);
    if polyline.len() < 2 || route.maneuvers.is_empty() { return None; }
    let mut best: Option<(usize, Maneuver, f64)> = None;
    for (index, maneuver) in route.maneuvers.iter().enumerate() {
        let projection = super::geometry::project_onto_polyline(&maneuver.location, &polyline);
        let Some(projection) = projection else { continue; };
        let delta = projection.distance_along_meters - progress_meters;
        if delta < -8.0 { continue; }
        if best.as_ref().map(|(_, _, distance)| delta < *distance).unwrap_or(true) {
            best = Some((index, maneuver.clone(), delta.max(0.0)));
        }
    }
    best.map(|(_, maneuver, distance)| (maneuver, distance))
}

fn nearest_road(location: Location, roads: &[SceneRoad]) -> Option<SceneRoad> {
    let mut best: Option<(SceneRoad, f64)> = None;
    for road in roads {
        let points = road.geometry.iter().map(|point| Location { lat: point.lat, lng: point.lng }).collect::<Vec<_>>();
        if points.len() < 2 { continue; }
        let distance = point_to_polyline_distance_meters(&location, &points).unwrap_or(f64::INFINITY);
        if best.as_ref().map(|(_, current)| distance < *current).unwrap_or(true) {
            best = Some((road.clone(), distance));
        }
    }
    best.map(|(road, _)| road)
}

fn maneuver_context(maneuver: Option<&Maneuver>) -> &'static str {
    let Some(maneuver) = maneuver else { return "none"; };
    let kind = maneuver.maneuver_type.to_ascii_lowercase();
    if kind.contains("roundabout") || kind.contains("rotary") { "roundabout" }
    else if kind.contains("merge") { "merge" }
    else if kind.contains("fork") { "fork" }
    else if kind.contains("ramp") { "ramp" }
    else if maneuver.is_complex { "complex" }
    else { "turn" }
}

fn count_nearby(location: Location, points: impl Iterator<Item = Location>, radius: f64) -> usize {
    points.filter(|point| location.distance_meters(point) <= radius).count()
}

fn hazard_intelligence(reports: &[NavigationReportInput], traffic_count: usize) -> RustHazardIntelligence {
    let critical = reports.iter().filter(|r| matches!(r.report_type.as_str(), "accident" | "closed_lane" | "hazard")).count();
    let jams = reports.iter().filter(|r| r.report_type == "traffic_jam").count();
    let closed = reports.iter().filter(|r| r.report_type == "closed_lane").count();
    let level = if critical > 0 { "critical" } else if jams > 0 { "elevated" } else { "none" };
    let report_confidence = if reports.is_empty() { 0.0 } else {
        reports.iter().map(|r| clamp01(r.confidence.unwrap_or(0.7))).sum::<f64>() / reports.len() as f64
    };
    let confidence = if level == "none" { 0.0 } else { (report_confidence.max(if traffic_count > 0 { 0.5 } else { 0.0 })).max(0.35).min(1.0) };
    RustHazardIntelligence { level: level.into(), nearby_critical_reports: critical, nearby_traffic_jams: jams, nearby_closed_lanes: closed, confidence }
}

fn lane_intelligence(road: Option<&SceneRoad>, maneuver: Option<&Maneuver>, current: Option<i32>) -> RustLaneIntelligence {
    let Some(current) = current else { return RustLaneIntelligence { current_lane_index: None, recommended_lane_indices: vec![], lane_alignment: "unknown".into(), lane_change_direction: "unknown".into(), required_lane_changes: 0, confidence: 0.0 }; };
    let Some(road) = road else { return RustLaneIntelligence { current_lane_index: Some(current), recommended_lane_indices: vec![], lane_alignment: "unknown".into(), lane_change_direction: "unknown".into(), required_lane_changes: 0, confidence: 0.0 }; };
    let count = road.lanes.unwrap_or_else(|| maneuver.and_then(|m| m.lanes.as_ref().map(|l| l.len() as u32)).unwrap_or(1)).clamp(1, 8) as i32;
    let modifier = maneuver.and_then(|m| m.modifier.as_deref()).unwrap_or("straight").to_ascii_lowercase();
    let mut recommended = Vec::new();
    let lanes = road.turn_lanes.as_ref().or_else(|| road.destination_lanes.as_ref());
    if let Some(lanes) = lanes {
        for (index, value) in lanes.iter().enumerate() {
            let value = value.to_ascii_lowercase();
            let wants = match modifier.as_str() {
                "left" | "sharp left" | "slight left" => value.contains("left"),
                "right" | "sharp right" | "slight right" => value.contains("right"),
                "uturn" => value.contains("reverse") || value.contains("uturn"),
                _ => value.contains("through") || value.contains("straight"),
            };
            if wants { recommended.push(index as i32); }
        }
    }
    if recommended.is_empty() && count == 1 { recommended.push(0); }
    if recommended.is_empty() {
        return RustLaneIntelligence { current_lane_index: Some(current), recommended_lane_indices: vec![], lane_alignment: "unknown".into(), lane_change_direction: "unknown".into(), required_lane_changes: 0, confidence: 0.35 };
    }
    let target = *recommended.iter().min_by_key(|lane| (*lane - current).abs()).unwrap();
    let changes = (target - current).abs();
    let alignment = if changes == 0 { "aligned" } else { "misaligned" };
    let direction = if changes == 0 { "stay" } else if target < current { "left" } else { "right" };
    RustLaneIntelligence { current_lane_index: Some(current), recommended_lane_indices: recommended, lane_alignment: alignment.into(), lane_change_direction: direction.into(), required_lane_changes: changes, confidence: if road.change_lanes.is_some() { 0.9 } else { 0.75 } }
}

fn intersection_intelligence(maneuver: Option<&Maneuver>, distance: Option<f64>) -> RustIntersectionIntelligence {
    let Some(maneuver) = maneuver else { return RustIntersectionIntelligence { complexity: "simple".into(), preparation_distance_meters: 0.0, confidence: 0.0, behavior: "unknown".into() }; };
    let kind = maneuver.maneuver_type.to_ascii_lowercase();
    let behavior = if kind.contains("roundabout") { "roundabout-entry" }
        else if kind.contains("merge") { "merge" }
        else if kind.contains("fork") { "split" }
        else if kind.contains("ramp") { "ramp-merge" }
        else if kind.contains("uturn") { "uturn" }
        else { "turn" };
    let complex = maneuver.is_complex || !matches!(behavior, "turn");
    let buffer = if complex { 180.0 } else { 120.0 };
    RustIntersectionIntelligence { complexity: if complex { "complex" } else { "simple" }.into(), preparation_distance_meters: distance.unwrap_or(buffer).min(buffer), confidence: 0.78, behavior: behavior.into() }
}

pub fn analyze(request: NavigationDecisionRequest) -> NavigationDecisionResponse {
    let location = request.location.unwrap_or(Location { lat: 0.0, lng: 0.0 });
    let graph = request.spatial_graph.clone().or_else(|| request.scene.as_ref().map(SpatialGraphContext::from_scene));
    let road = graph.as_ref().and_then(|graph| {
        request.current_way_id.and_then(|id| graph.road_by_way_id(id)).or_else(|| graph.nearest_road(&location))
    }).map(|road| SceneRoad {
        osm_id: road.way_id.map(|id| id as u64), node_ids: road.node_ids, geometry: road.geometry.iter().map(|p| crate::models::SceneCoord { lat: p.lat, lng: p.lng }).collect(),
        highway: road.highway, name: road.name, lanes: road.lanes, oneway: road.oneway, oneway_reverse: road.oneway_reverse, surface: road.surface, smoothness: road.smoothness, lit: false,
        maxspeed: road.maxspeed_kph.map(|v| format!("{} km/h", v)), bridge: road.bridge, tunnel: road.tunnel, turn_lanes: road.turn_lanes, change_lanes: road.change_lanes, destination_lanes: road.destination_lanes, toll: road.toll
    });
    let tracking = route_tracking(request.route.as_ref(), request.location, request.previous_progress_meters);
    let next = tracking.next_maneuver_index.and_then(|_| next_maneuver_at_progress(request.route.as_ref(), tracking.progress_meters));
    let maneuver_distance = tracking.next_maneuver_distance_meters.or_else(|| next.as_ref().map(|(_, distance)| *distance));
    let maneuver = next.as_ref().map(|(maneuver, _)| maneuver);
    let traffic_count = count_nearby(location, request.traffic_vehicles.iter().take(2048).map(|v| v.location), 120.0);
    let reports_count = count_nearby(location, request.reports.iter().take(512).map(|r| r.location), 150.0);
    let nearby_signals = request.scene.as_ref().map(|s| count_nearby(location, s.signals.iter().map(|p| Location { lat: p.lat, lng: p.lng }), 80.0)).unwrap_or(0);
    let nearby_crossings = request.scene.as_ref().map(|s| count_nearby(location, s.crossings.iter().map(|p| Location { lat: p.lat, lng: p.lng }), 80.0)).unwrap_or(0);
    let nearby_stops = request.scene.as_ref().map(|s| count_nearby(location, s.stops.iter().map(|p| Location { lat: p.lat, lng: p.lng }), 100.0)).unwrap_or(0);
    let road_distance = road.as_ref().map(|r| {
        let points = r.geometry.iter().map(|p| Location { lat: p.lat, lng: p.lng }).collect::<Vec<_>>();
        point_to_polyline_distance_meters(&location, &points).unwrap_or(200.0)
    }).unwrap_or(200.0);
    let road_evidence = (1.0 - road_distance / 80.0).max(0.0).min(1.0);
    let maneuver_evidence = maneuver_distance.map(|d| (1.0 - d / 500.0).max(0.0).min(1.0)).unwrap_or(0.0);
    // A route is authoritative navigation evidence even when scene/road context
    // has not arrived yet. Do not let the absence of optional scene data turn a
    // known upcoming route maneuver into an "uncertain" decision.
    let route_evidence = if request.route.is_some() { 0.25 } else { 0.0 };
    let confidence = (road_evidence * 0.45
        + maneuver_evidence * 0.30
        + route_evidence
        + if request.scene.is_some() { 0.20 } else { 0.0 })
        .clamp(0.0, 1.0);
    let bounded_reports = request.reports.iter().take(512).cloned().collect::<Vec<_>>();
    let hazard = hazard_intelligence(&bounded_reports, traffic_count);
    let lane = lane_intelligence(road.as_ref(), maneuver, request.current_lane_index);
    let intersection = intersection_intelligence(maneuver, maneuver_distance);
    let speed_limit = parse_speed(road.as_ref().and_then(|r| r.maxspeed.as_deref()));
    let spatial = RustSpatialIntelligence {
        road_class: classify_road(road.as_ref().and_then(|r| r.highway.as_deref())).into(),
        road_name: road.as_ref().and_then(|r| r.name.clone()),
        way_id: road.as_ref().and_then(|r| r.osm_id).map(|id| id as i64).or(request.current_way_id),
        lane_count: road.as_ref().and_then(|r| r.lanes.map(|v| v as i32)),
        one_way: road.as_ref().map(|r| r.oneway),
        speed_limit_kph: speed_limit,
        maneuver: maneuver_context(maneuver).into(),
        maneuver_distance_meters: maneuver_distance,
        next_maneuver: maneuver.cloned(),
        nearby_signals,
        nearby_crossings,
        nearby_stops,
        nearby_reports: reports_count,
        nearby_traffic_vehicles: traffic_count,
        hazard_intelligence: hazard.clone(),
        lane_intelligence: lane.clone(),
        intersection_intelligence: intersection.clone(),
        confidence,
    };

    let mut guidance = RustSpatialGuidance { action: "continue".into(), confidence, priority: "normal".into(), reason: "no-immediate-spatial-hazard".into(), target_speed_mps: None };
    if spatial.hazard_intelligence.level == "critical" {
        guidance = RustSpatialGuidance { action: "high-alert".into(), confidence: spatial.hazard_intelligence.confidence, priority: "critical".into(), reason: if spatial.hazard_intelligence.nearby_closed_lanes > 0 { "closed-lane-nearby" } else { "road-hazard-nearby" }.into(), target_speed_mps: None };
    } else if confidence < 0.35 {
        guidance = RustSpatialGuidance { action: "uncertain".into(), confidence, priority: "elevated".into(), reason: "limited-spatial-confidence".into(), target_speed_mps: None };
    } else {
        let complex = matches!(spatial.maneuver.as_str(), "complex" | "roundabout" | "fork" | "ramp");
        let imminent = maneuver_distance.map(|d| d <= if complex { 180.0 } else { 120.0 }).unwrap_or(false);
        let very_imminent = maneuver_distance.map(|d| d <= if complex { 80.0 } else { 55.0 }).unwrap_or(false);
        let target_limit = speed_limit.map(|kph| kph / 3.6);
        let speed_too_high = match (request.speed_mps, target_limit) { (Some(speed), Some(limit)) => speed > limit * 1.08, _ => false };
        if speed_too_high { guidance = RustSpatialGuidance { action: "slow".into(), confidence, priority: "elevated".into(), reason: "above-known-speed-limit".into(), target_speed_mps: target_limit }; }
        else if very_imminent && complex { guidance = RustSpatialGuidance { action: "high-alert".into(), confidence, priority: "critical".into(), reason: "complex-maneuver-ahead".into(), target_speed_mps: target_limit.map(|v| v.min(12.0)) }; }
        else if imminent && spatial.maneuver != "none" { guidance = RustSpatialGuidance { action: "prepare".into(), confidence, priority: "elevated".into(), reason: "maneuver-ahead".into(), target_speed_mps: None }; }
        else if spatial.hazard_intelligence.level == "elevated" { guidance = RustSpatialGuidance { action: "prepare".into(), confidence: confidence.min(spatial.hazard_intelligence.confidence.max(confidence)), priority: "elevated".into(), reason: "traffic-hazard-nearby".into(), target_speed_mps: None }; }
        else if lane.lane_alignment == "misaligned" && lane.required_lane_changes > 0 { guidance = RustSpatialGuidance { action: "prepare".into(), confidence: confidence.min(lane.confidence), priority: "elevated".into(), reason: "recommended-lane-change".into(), target_speed_mps: None }; }
        else if nearby_signals > 0 || nearby_crossings > 0 { guidance = RustSpatialGuidance { action: "prepare".into(), confidence, priority: "elevated".into(), reason: "nearby-road-user-control".into(), target_speed_mps: None }; }
    }

    let base_confidence = clamp01(spatial.confidence.min(guidance.confidence));
    let graph_restriction = graph.as_ref().and_then(|graph| {
        graph.restriction_between(request.current_way_id, request.next_way_id).map(|restriction| restriction.restriction.clone())
    });
    let restriction_blocked = request.restriction_prohibited && request.restriction_confidence >= 0.65 || graph_restriction.as_ref().map(|value| value.starts_with("no_") || value.starts_with("only_")).unwrap_or(false);
    let driver = if request.route.is_some() && (tracking.off_route || request.route_reacquire) {
        RustDriverDecision { action: "reroute".into(), priority: "critical".into(), confidence: tracking.confidence.max(base_confidence), reason: if tracking.off_route { "off-route" } else { "route-reacquisition" }.into(), target_speed_mps: None, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else if restriction_blocked {
        RustDriverDecision { action: "reroute".into(), priority: "critical".into(), confidence: clamp01(request.restriction_confidence), reason: graph_restriction.as_deref().unwrap_or("prohibited-turn-or-route-restriction").to_string(), target_speed_mps: None, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else if hazard.level == "critical" {
        RustDriverDecision { action: "high-alert".into(), priority: "critical".into(), confidence: clamp01(hazard.confidence.max(base_confidence)), reason: if hazard.nearby_closed_lanes > 0 { "closed-lane-nearby" } else { "road-hazard-nearby" }.into(), target_speed_mps: guidance.target_speed_mps, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else if intersection.complexity == "complex" && maneuver_distance.map(|d| d <= intersection.preparation_distance_meters).unwrap_or(false) {
        RustDriverDecision { action: "prepare".into(), priority: "elevated".into(), confidence: clamp01(base_confidence.min(intersection.confidence)), reason: format!("complex-{}-approach", intersection.behavior), target_speed_mps: guidance.target_speed_mps, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else if request.route_reacquire || guidance.action == "uncertain" || base_confidence < 0.35 {
        RustDriverDecision { action: "uncertain".into(), priority: "elevated".into(), confidence: base_confidence, reason: if request.route_reacquire { "route-reacquisition" } else { "limited-spatial-confidence" }.into(), target_speed_mps: None, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else if lane.lane_alignment == "misaligned" && lane.required_lane_changes > 0 && lane.confidence >= 0.55 {
        RustDriverDecision { action: "lane-change".into(), priority: "elevated".into(), confidence: base_confidence.min(lane.confidence), reason: "recommended-lane-change".into(), target_speed_mps: guidance.target_speed_mps, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    } else {
        RustDriverDecision { action: guidance.action.clone(), priority: guidance.priority.clone(), confidence: base_confidence, reason: guidance.reason.clone(), target_speed_mps: guidance.target_speed_mps, lane_change_direction: lane.lane_change_direction.clone(), target_lane_index: lane.recommended_lane_indices.first().copied() }
    };

    let phase = if request.route.is_none() { "idle" } else if tracking.arrived { "arrived" } else if request.route_reacquire || tracking.off_route { "rerouting" } else { "navigating" };
    NavigationDecisionResponse {
        spatial_intelligence: spatial,
        spatial_guidance: guidance,
        driver_decision: driver,
        route_tracking: tracking,
        navigation_state: RustNavigationState { phase: phase.into(), session_active: request.route.is_some() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{RouteCoord, RouteSegment};

    fn straight_route() -> Route3DHighlight {
        Route3DHighlight {
            provider: Some("osrm".into()),
            segments: vec![RouteSegment {
                coords: vec![
                    RouteCoord { lat: 0.0, lng: 0.0, alt: 0.0 },
                    RouteCoord { lat: 0.0, lng: 0.01, alt: 0.0 },
                ],
                is_highlighted: true,
                color: "#00ff88".into(),
                lane_index: None,
            }],
            maneuvers: vec![Maneuver {
                maneuver_type: "turn".into(),
                modifier: Some("right".into()),
                location: Location { lat: 0.0, lng: 0.008 },
                bearing_before: 90.0,
                instruction: "Turn right".into(),
                is_complex: false,
                lanes: None,
            }],
            duration_seconds: Some(60.0),
            distance_meters: Some(1000.0),
        }
    }

    #[test]
    fn runtime_detects_upcoming_maneuver() {
        let result = analyze(NavigationDecisionRequest {
            location: Some(Location { lat: 0.0, lng: 0.007 }),
            route: Some(straight_route()),
            scene: None,
            current_way_id: None,
            next_way_id: None,
            current_lane_index: None,
            reports: vec![],
            traffic_vehicles: vec![],
            speed_mps: Some(8.0),
            heading_degrees: None,
            route_reacquire: false,
            restriction_prohibited: false,
            restriction_confidence: 0.0,
            previous_progress_meters: None,
            spatial_graph: None,
        });
        assert_eq!(result.spatial_intelligence.maneuver, "turn");
        assert!(result.spatial_intelligence.maneuver_distance_meters.unwrap() > 0.0);
        assert_eq!(result.spatial_guidance.action, "prepare");
    }

    #[test]
    fn route_tracking_owns_progress_and_off_route_state() {
        let route = straight_route();
        let on = route_tracking(Some(&route), Some(Location { lat: 0.0, lng: 0.004 }), None);
        assert!(on.on_route);
        assert!(!on.off_route);
        assert!(on.progress_meters > 300.0);
        let farther = route_tracking(Some(&route), Some(Location { lat: 0.002, lng: 0.004 }), Some(on.progress_meters));
        assert!(farther.off_route);
        assert!(farther.progress_meters >= on.progress_meters);
    }

    #[test]
    fn route_tracking_advances_to_the_next_maneuver_without_browser_matching() {
        let mut route = straight_route();
        route.maneuvers.push(Maneuver {
            maneuver_type: "turn".into(),
            modifier: Some("left".into()),
            location: Location { lat: 0.0, lng: 0.009 },
            bearing_before: 90.0,
            instruction: "Turn left".into(),
            is_complex: false,
            lanes: None,
        });
        let tracking = route_tracking(Some(&route), Some(Location { lat: 0.0, lng: 0.0085 }), None);
        assert_eq!(tracking.next_maneuver_index, Some(1));
        assert!(tracking.next_maneuver_distance_meters.unwrap() > 0.0);
        assert!(!tracking.maneuver_passed);
    }

    #[test]
    fn route_tracking_reports_maneuvers_complete_after_progress() {
        let route = straight_route();
        let tracking = route_tracking(Some(&route), Some(Location { lat: 0.0, lng: 0.0095 }), None);
        assert!(tracking.maneuver_passed);
        assert_eq!(tracking.next_maneuver_index, None);
    }

    #[test]
    fn critical_road_report_becomes_high_alert() {
        let result = analyze(NavigationDecisionRequest {
            location: Some(Location { lat: 0.0, lng: 0.004 }),
            route: Some(straight_route()),
            scene: None,
            current_way_id: None,
            next_way_id: None,
            current_lane_index: None,
            reports: vec![NavigationReportInput {
                location: Location { lat: 0.0, lng: 0.004 },
                report_type: "closed_lane".into(),
                confidence: Some(0.95),
            }],
            traffic_vehicles: vec![],
            speed_mps: Some(10.0),
            heading_degrees: None,
            route_reacquire: false,
            restriction_prohibited: false,
            restriction_confidence: 0.0,
            previous_progress_meters: None,
            spatial_graph: None,
        });
        assert_eq!(result.spatial_guidance.action, "high-alert");
        assert_eq!(result.driver_decision.action, "high-alert");
    }
    #[test]
    fn off_route_raw_gps_forces_reroute_and_state_consistency() {
        let route = straight_route();
        let result = analyze(NavigationDecisionRequest {
            location: Some(Location { lat: 0.002, lng: 0.004 }),
            route: Some(route),
            scene: None,
            current_way_id: None,
            next_way_id: None,
            current_lane_index: None,
            reports: vec![],
            traffic_vehicles: vec![],
            speed_mps: Some(8.0),
            heading_degrees: None,
            route_reacquire: false,
            restriction_prohibited: false,
            restriction_confidence: 0.0,
            previous_progress_meters: None,
            spatial_graph: None,
        });
        assert!(result.route_tracking.off_route);
        assert_eq!(result.driver_decision.action, "reroute");
        assert_eq!(result.navigation_state.phase, "rerouting");
    }

    #[test]
    fn arrival_requires_being_on_route() {
        let route = straight_route();
        let on_route = analyze(NavigationDecisionRequest {
            location: Some(Location { lat: 0.0, lng: 0.0099 }),
            route: Some(route.clone()),
            scene: None, current_way_id: None, next_way_id: None, current_lane_index: None,
            reports: vec![], traffic_vehicles: vec![], speed_mps: None, heading_degrees: None,
            route_reacquire: false, restriction_prohibited: false, restriction_confidence: 0.0,
            previous_progress_meters: None,
            spatial_graph: None,
        });
        assert!(on_route.route_tracking.arrived);

        let off_route = analyze(NavigationDecisionRequest {
            location: Some(Location { lat: 0.00025, lng: 0.0099 }),
            route: Some(route),
            scene: None, current_way_id: None, next_way_id: None, current_lane_index: None,
            reports: vec![], traffic_vehicles: vec![], speed_mps: None, heading_degrees: None,
            route_reacquire: false, restriction_prohibited: false, restriction_confidence: 0.0,
            previous_progress_meters: None,
            spatial_graph: None,
        });
        assert!(!off_route.route_tracking.arrived);
        assert!(off_route.route_tracking.off_route);
    }

    #[test]
    fn session_progress_is_monotonic_and_maneuver_cursor_uses_it() {
        let mut session = NavigationSession::new(NavigationSessionStart {
            route: Some(straight_route()), scene: None, current_way_id: None, spatial_graph: None,
        });
        let first = session.decide(NavigationSessionObservation {
            location: Some(Location { lat: 0.0, lng: 0.004 }), current_way_id: None, next_way_id: None, current_lane_index: None,
            reports: vec![], traffic_vehicles: vec![], speed_mps: None, heading_degrees: None,
            route_reacquire: false, restriction_prohibited: false, restriction_confidence: 0.0,
        });
        let second = session.decide(NavigationSessionObservation {
            location: Some(Location { lat: 0.0, lng: 0.003 }), current_way_id: None, next_way_id: None, current_lane_index: None,
            reports: vec![], traffic_vehicles: vec![], speed_mps: None, heading_degrees: None,
            route_reacquire: false, restriction_prohibited: false, restriction_confidence: 0.0,
        });
        assert!(second.route_tracking.progress_meters >= first.route_tracking.progress_meters);
    }

}


/// Stateful navigation session. The route/scene topology is installed once;
/// subsequent GPS ticks carry only changing observations. This keeps the
/// hot navigation path small and avoids repeatedly serializing route geometry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationSessionStart {
    pub route: Option<Route3DHighlight>,
    pub scene: Option<SceneContext>,
    pub current_way_id: Option<i64>,
    #[serde(default)]
    pub spatial_graph: Option<SpatialGraphContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationSessionObservation {
    pub location: Option<Location>,
    pub current_way_id: Option<i64>,
    #[serde(default)]
    pub next_way_id: Option<i64>,
    pub current_lane_index: Option<i32>,
    #[serde(default)]
    pub reports: Vec<NavigationReportInput>,
    #[serde(default)]
    pub traffic_vehicles: Vec<TrafficVehicleInput>,
    pub speed_mps: Option<f64>,
    pub heading_degrees: Option<f64>,
    #[serde(default)]
    pub route_reacquire: bool,
    #[serde(default)]
    pub restriction_prohibited: bool,
    #[serde(default)]
    pub restriction_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationSessionContextUpdate {
    pub route: Option<Route3DHighlight>,
    pub scene: Option<SceneContext>,
    pub current_way_id: Option<i64>,
    #[serde(default)]
    pub spatial_graph: Option<SpatialGraphContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationSessionResponse {
    pub session_id: String,
}

#[derive(Debug, Clone)]
pub struct NavigationSession {
    pub route: Option<Route3DHighlight>,
    pub scene: Option<SceneContext>,
    pub current_way_id: Option<i64>,
    pub spatial_graph: Option<SpatialGraphContext>,
    pub last_progress_meters: Option<f64>,
}

impl NavigationSession {
    pub fn new(start: NavigationSessionStart) -> Self {
        Self { route: start.route, scene: start.scene, current_way_id: start.current_way_id, spatial_graph: start.spatial_graph, last_progress_meters: None }
    }

    pub fn update_context(&mut self, update: NavigationSessionContextUpdate) {
        if update.route.is_some() {
            self.route = update.route;
            self.last_progress_meters = None;
        }
        if update.scene.is_some() {
            self.scene = update.scene;
        }
        if update.current_way_id.is_some() {
            self.current_way_id = update.current_way_id;
        }
        if update.spatial_graph.is_some() {
            self.spatial_graph = update.spatial_graph;
        }
    }

    pub fn decide(&mut self, observation: NavigationSessionObservation) -> NavigationDecisionResponse {
        if observation.current_way_id.is_some() {
            self.current_way_id = observation.current_way_id;
        }
        let decision = analyze(NavigationDecisionRequest {
            location: observation.location,
            route: self.route.clone(),
            scene: self.scene.clone(),
            current_way_id: self.current_way_id,
            next_way_id: observation.next_way_id,
            current_lane_index: observation.current_lane_index,
            reports: observation.reports,
            traffic_vehicles: observation.traffic_vehicles,
            speed_mps: observation.speed_mps,
            heading_degrees: observation.heading_degrees,
            route_reacquire: observation.route_reacquire,
            restriction_prohibited: observation.restriction_prohibited,
            restriction_confidence: observation.restriction_confidence,
            previous_progress_meters: self.last_progress_meters,
            spatial_graph: self.spatial_graph.clone(),
        });
        self.last_progress_meters = Some(decision.route_tracking.progress_meters);
        decision
    }
}
