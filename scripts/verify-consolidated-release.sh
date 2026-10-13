#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

printf '\n== STREEPT CONSOLIDATED RELEASE CHECK ==\n'
bash scripts/verify-final.sh
bash scripts/verify-navigation-core.sh
python3 - <<'PY'
import json
from pathlib import Path
root = Path('.')
package = json.loads((root / 'frontend/package.json').read_text())
assert package['engines']['node'] == '>=22.0.0 <23', 'Frontend should use the Docker/CI Node 22 line.'
assert 'test:all' in package['scripts'] and 'build' in package['scripts'] and 'test' in package['scripts']
bridge = (root / 'frontend/src/navigation/rust/navigationSession.ts').read_text()
assert "}, 5000);" in bridge and "}, 4000);" in bridge and "}, 2500, controller.signal);" in bridge
assert 'this.deleteSession(createdSessionId)' in bridge
assert 'slice(-256)' in bridge and 'slice(-1024)' in bridge
view = (root / 'frontend/src/components/NavigationView.tsx').read_text()
assert "(!navigationStarted || gpsStatus !== 'good')" in view
assert 'navigation-health navigation-health-' not in view, 'Conflicting GPS health pill must not be rendered.'
scene = (root / 'frontend/src/components/ImmersiveTurnView.tsx').read_text()
assert "pitch: Cesium.Math.toRadians(pitchDegrees)" in scene
assert "viewer.scene.skyAtmosphere.show = false" in scene
assert "if (viewer.scene.skyBox) viewer.scene.skyBox.show = false" in scene
assert 'height: 0.36' in scene
routes = (root / 'backend/src/routes.rs').read_text()
handlers = (root / 'backend/src/handlers.rs').read_text()
assert '"/navigation/session/:session_id", axum::routing::delete(handlers::navigation_session_stop)' in routes
assert 'pub async fn navigation_session_stop' in handlers
assert 'client_report_id' in handlers and 'ON CONFLICT (client_report_id)' in handlers
assert 'idx_reports_client_report_id' in (root / 'backend/migrations/006_idempotent_community_reports.sql').read_text()
queue = (root / 'frontend/src/navigation/offlineReportQueue.ts').read_text()
assert 'MAX_PENDING = 100' in queue and 'listPendingReports' in queue and 'removePendingReport' in queue
view_reports = (root / 'frontend/src/components/NavigationView.tsx').read_text()
assert 'setReports((prev) => [optimistic, ...prev])' in view_reports
assert 'void (async () =>' in view_reports
cache = (root / 'frontend/src/navigation/offlineMapCache.ts').read_text()
assert 'PREFETCH_CONCURRENCY = 6' in cache and 'sampleRouteIndices' in cache
assert (root / 'frontend/src/navigation/offlineMapCache.test.ts').exists()
sw = (root / 'frontend/public/sw.js').read_text()
assert 'beginBackgroundRefresh' in sw and 'streept-runtime-v3' in sw, 'Background cache refresh behavior is missing.'
for path in root.rglob('*'):
    if path.is_file() and path.suffix in {'.ts', '.tsx', '.rs', '.css', '.json', '.yml', '.yaml'}:
        content = path.read_text(errors='ignore')
        assert '<<<<<<< HEAD' not in content and '>>>>>>> ' not in content, f'Conflict marker in {path}'
print('Consolidated R10 invariants: PASS')
PY
python3 -m compileall -q scripts
printf 'Python script syntax: PASS\n'
if command -v cargo >/dev/null 2>&1; then
  (cd backend && cargo test)
else
  printf 'Cargo tests: SKIPPED (Cargo is not installed in this environment)\n'
fi
if command -v docker >/dev/null 2>&1; then
  docker compose config >/dev/null
else
  printf 'Docker validation: SKIPPED (Docker is not installed in this environment)\n'
fi
printf '\nConsolidated release checks completed.\n'
