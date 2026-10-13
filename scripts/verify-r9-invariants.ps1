$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

$routes = Get-Content (Join-Path $root 'backend/src/routes.rs') -Raw
if ($routes -notmatch '"/navigation/session/:session_id"\s*,\s*axum::routing::delete\(handlers::navigation_session_stop\)') {
  throw 'Navigation session DELETE endpoint is not registered.'
}

$session = Get-Content (Join-Path $root 'frontend/src/navigation/rust/navigationSession.ts') -Raw
foreach ($pattern in @('}, 5000\);', '}, 4000\);', '}, 2500, controller\.signal\);', 'this\.deleteSession\(createdSessionId\)', 'slice\(-256\)', 'slice\(-1024\)')) {
  if ($session -notmatch $pattern) { throw "Missing Rust session lifecycle invariant: $pattern" }
}

$view = Get-Content (Join-Path $root 'frontend/src/components/NavigationView.tsx') -Raw
if ($view -notmatch '\(!navigationStarted \|\| gpsStatus !== ''good''\)') { throw 'GPS status visibility must use the canonical gpsStatus value.' }
if ($view -match 'navigation-health navigation-health-') { throw 'Conflicting GPS health text is still rendered in the status pill.' }

$immersive = Get-Content (Join-Path $root 'frontend/src/components/ImmersiveTurnView.tsx') -Raw
foreach ($pattern in @('pitch: Cesium\.Math\.toRadians\(pitchDegrees\)', 'viewer\.scene\.skyAtmosphere\.show = false', 'if \(viewer\.scene\.skyBox\) viewer\.scene\.skyBox\.show = false', 'viewer\.scene\.fog\.enabled = false', 'height: 0\.36')) {
  if ($immersive -notmatch $pattern) { throw "Missing immersive scene invariant: $pattern" }
}

if (-not (Test-Path (Join-Path $root 'frontend/src/navigation/rust/navigationSession.test.ts'))) {
  throw 'Missing Rust session lifecycle regression tests.'
}
Write-Host 'R9 targeted invariants: PASS' -ForegroundColor Green

$offlineQueue = Get-Content (Join-Path $root 'frontend/src/navigation/offlineReportQueue.ts') -Raw
foreach ($pattern in @('MAX_PENDING = 100', 'listPendingReports', 'removePendingReport')) {
  if ($offlineQueue -notmatch $pattern) { throw "Missing offline report queue invariant: $pattern" }
}
$offlineCache = Get-Content (Join-Path $root 'frontend/src/navigation/offlineMapCache.ts') -Raw
if ($offlineCache -notmatch 'PREFETCH_CONCURRENCY = 6' -or $offlineCache -notmatch 'sampleCount') { throw 'Offline route tile prefetch must be bounded and sample the whole route.' }
$serviceWorker = Get-Content (Join-Path $root 'frontend/public/sw.js') -Raw
if ($serviceWorker -notmatch 'Stale-while-revalidate' -or $serviceWorker -notmatch 'streept-runtime-v3') { throw 'Instant stale-while-revalidate behavior is missing.' }
$migration = Get-Content (Join-Path $root 'backend/migrations/006_idempotent_community_reports.sql') -Raw
if ($migration -notmatch 'idx_reports_client_report_id') { throw 'Offline report idempotency migration is missing.' }
