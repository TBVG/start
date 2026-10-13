use axum::{
    extract::{ws::WebSocketUpgrade, State},
    middleware::from_fn,
    routing::{get, post},
    Router,
};

use crate::geocode;
use crate::handlers;
use crate::rate_limit;
use crate::websocket;
use crate::AppState;

pub fn create_api_router() -> Router<AppState> {
    Router::new()
        .layer(from_fn(rate_limit::limit_global))
        .route(
            "/auth/register",
            post(handlers::register).layer(from_fn(rate_limit::limit_register)),
        )
        .route(
            "/auth/login",
            post(handlers::login).layer(from_fn(rate_limit::limit_login)),
        )
        .route("/geocode", get(geocode::geocode_search).layer(from_fn(rate_limit::limit_geocode)))
        .route("/parking", get(handlers::get_parking))
        .route("/parking/cars", get(handlers::get_parked_cars))
        .route("/traffic", get(handlers::get_live_traffic))
        .route("/traffic/vehicles", get(handlers::get_live_traffic_vehicles))
        .route("/traffic/vehicles/ingest", post(handlers::ingest_live_traffic_vehicles))
        .route("/spatial-observations", post(handlers::ingest_spatial_observations).layer(from_fn(rate_limit::limit_spatial_observations)))
        .route("/road-intelligence/batch", get(handlers::get_road_intelligence_batch))
        .route("/road-intelligence/temporal", get(handlers::get_road_intelligence_temporal))
        .route("/road-intelligence", get(handlers::get_road_intelligence))
        .route("/offline/plan", get(handlers::get_offline_plan))
        .route("/scene-context", get(handlers::get_scene_context))
        .route("/scene-tile", get(handlers::get_scene_tile))
        .route("/map-tile/:z/:x/:y", get(handlers::get_map_tile))
        .route("/map-label-tile/:z/:x/:y", get(handlers::get_map_label_tile))
        .route("/imagery-tile/:z/:x/:y", get(handlers::get_imagery_tile))
        .route("/spatial/manifest", get(handlers::get_spatial_manifest))
        .route("/spatial/status", get(handlers::get_spatial_data_status))
        .route("/spatial/graph-tile", get(handlers::get_spatial_graph_tile))
        .route(
            "/parking/checkin",
            post(handlers::checkin_parking).layer(from_fn(rate_limit::limit_parking_reserve)),
        )
        .route("/parking/heartbeat", post(handlers::parking_heartbeat))
        .route("/parking/checkout", post(handlers::checkout_parking))
        .route("/reports", get(handlers::get_reports))
        .route(
            "/reports",
            post(handlers::create_report).layer(from_fn(rate_limit::limit_report_creation)),
        )
        .route(
            "/reports/:id/confirm",
            post(handlers::confirm_report).layer(from_fn(rate_limit::limit_report_vote)),
        )
        .route(
            "/reports/:id/dismiss",
            post(handlers::dismiss_report).layer(from_fn(rate_limit::limit_report_vote)),
        )
        .route("/billboards", get(handlers::get_billboards))
        .route("/billboards/:id/moderate", post(handlers::moderate_billboard))
        .route("/route", get(handlers::get_route))
        .route("/navigation/analyze", post(handlers::analyze_navigation))
        .route("/navigation/product-intelligence", post(handlers::navigation_product_intelligence))
        .route("/navigation/decision", post(handlers::navigation_decision))
        .route("/navigation/session", post(handlers::navigation_session_start).layer(from_fn(rate_limit::limit_navigation_session_start)))
        .route("/navigation/session/:session_id/step", post(handlers::navigation_session_step).layer(from_fn(rate_limit::limit_navigation_step)))
        .route("/navigation/session/:session_id/context", post(handlers::navigation_session_context))
        .route("/navigation/session/:session_id", axum::routing::delete(handlers::navigation_session_stop))
        .route("/ws", get(handle_websocket_upgrade))
}

async fn handle_websocket_upgrade(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> axum::response::Response {
    ws.on_upgrade(move |socket| websocket::handle_websocket(socket, state))
}

