# Streept Production Hardening

This pass covers the engineering baseline for performance, security and product polish. It is not a substitute for the final deployment/security review.

## Performance

- Nginx caches map, label and imagery tiles at the edge and serves stale tiles while refreshing.
- API JSON responses are gzip-compressed by the Rust server.
- Request bodies are capped by `MAX_REQUEST_BODY_BYTES` (default 512 KiB).
- Route, scene and spatial graph stores use bounded in-memory caches.
- The spatial graph and scene datasets are lazy-loaded from versioned shards instead of being fully deserialized at startup.
- Frontend route/scene persistence uses a fast synchronous cache plus IndexedDB fallback.
- The service worker caches the app shell and map assets for offline continuity.
- WebSocket connections have long proxy read/send timeouts while ordinary HTTP requests retain bounded timeouts.

## Security

Production must set:

- `JWT_SECRET` — at least 32 characters and generated randomly.
- `METRICS_TOKEN` — at least 24 random characters. `/metrics` is not public in production without this header.
- `CORS_ORIGIN` — one explicit HTTPS origin.
- `STREEPT_ENV=production`.
- A private Postgres connection string; do not expose Postgres publicly.
- A first-party/regional routing provider; do not make public routing services part of the production SLA.

The backend container runs as an unprivileged UID. The browser edge sends the real client IP to the API so rate limits remain per-user rather than collapsing all clients behind the proxy address.

Nginx adds CSP, frame, content-type, referrer, permissions and cross-origin isolation-related headers. Review the CSP whenever another third-party SDK is introduced.

## Product quality

The UI is designed around a consistent road-material visual language, touch-safe controls, reduced-motion support, safe-area handling, offline status, responsive layouts, and lazy immersive rendering. The immersive scene remains an enhancement: failure to load terrain/Cesium must not prevent ordinary 2D navigation.

## Before public launch

Still required: dependency vulnerability scanning, secret rotation procedure, external penetration test, real-device GPS testing, load testing, multi-region failover testing, legal/licensing review of every map/imagery/terrain provider, and an operational incident/rollback plan.
