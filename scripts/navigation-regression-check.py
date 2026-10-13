#!/usr/bin/env python3
"""Source-level guard for route-selection regressions that do not need a backend."""
from pathlib import Path

source = (Path(__file__).resolve().parents[1] / "frontend/src/components/NavigationView.tsx").read_text()

assert "const resetRouteForDestinationChange = () => {" in source
reset = source.split("const resetRouteForDestinationChange = () => {", 1)[1].split("};", 1)[0]
for invariant in (
    "routeRequestIdRef.current += 1",
    "lastPreviewRouteRef.current = null",
    "setRouteOptions([])",
    "setRouteError(null)",
    "dispatchNavigation({ type: 'PLAN' })",
):
    assert invariant in reset, f"Destination reset missing invariant: {invariant}"

parking = source.split("const handleNavigateToParking = (lot: ParkingLot) => {", 1)[1].split("};", 1)[0]
map_click = source.split("const handleMapClick = (e: L.LeafletMouseEvent) => {", 1)[1].split("const intelligencePresentation", 1)[0]
search_pick = source.split("const handleSelectSearchResult = (result: GeocodeResult) => {", 1)[1].split("};", 1)[0]
for name, handler in (("parking", parking), ("map pin", map_click), ("search result", search_pick)):
    assert "resetRouteForDestinationChange()" in handler, f"{name} destination selection does not reset old route"

preview = source.split("const routeOrigin = customStart ?? userLocation;", 1)[1].split("// Flatten the route's segments", 1)[0]
assert "if (routeOptions.length > 0) return;" in preview
assert "lastPreviewRouteRef.current = null" in reset
print("Navigation regression checks PASS: map pin, parking and search selections invalidate stale routes")

# Active navigation must expose a failed reroute in the cockpit, not only in the
# trip-planning card (which is hidden after navigation starts).
assert 'className="nav-cockpit-route-error" role="alert"' in source, "Active reroute failure is not visible"
reroute_error = source.split('className="nav-cockpit-route-error"', 1)[1].split('</div>', 4)[0]
assert 'Route update failed' in reroute_error
assert 'loadRoute(userLocation, destination, true)' in source, "Reroute retry must preserve the active navigation session"
print("Active navigation recovery checks PASS: reroute failures stay visible and can be retried")

# GPS permission/availability diagnostics should be actionable and rendered.
gps_helper = (Path(__file__).resolve().parents[1] / "frontend/src/navigation/geolocationDiagnostics.ts").read_text()
assert "geolocationAvailabilityMessage" in source
assert "geolocationErrorMessage(error.code)" in source
assert "GPS signal interrupted. Keeping the last known position" in source
assert "Location permission is blocked" in gps_helper
print("GPS recovery checks PASS: secure-context, unsupported API and GPS errors are explained")

# Swapping custom endpoints changes the route identity and must invalidate the
# previous route before either endpoint is updated.
swap = source.split('const handleSwapStartAndDestination = () => {', 1)[1].split('};', 1)[0]
assert 'resetRouteForDestinationChange()' in swap, 'Endpoint swap can reuse a stale route'
assert swap.index('resetRouteForDestinationChange()') < swap.index('setCustomStart(destination)'), 'Route reset must happen before endpoint swap'
print('Endpoint swap checks PASS: old-direction routes are invalidated before swapping')

stop = source.split('const handleStopNavigation = () => {', 1)[1].split('};', 1)[0]
assert 'setRouteError(null)' in stop, 'Stopping navigation should clear stale route errors'
print('Navigation stop checks PASS: stale reroute errors are cleared when returning to planning')

# Start Navigation must validate route identity before mutating session/follow state.
start = source.split("const handleStartNavigation = () => {", 1)[1].split("};", 1)[0]
assert start.index("if (!destination)") < start.index("followMapRef.current = true"), "Start must validate destination before changing follow mode"
assert start.index("if (!route)") < start.index("dispatchNavigation({ type: 'START', hasRoute: true })"), "Start must validate route before entering navigation"
assert "Choose a destination before starting navigation." in start
assert "Your route is not ready yet." in start
print("Start navigation guard checks PASS: missing destination/route are explained without entering navigation")
