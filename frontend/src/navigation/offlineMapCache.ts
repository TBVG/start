import { Location } from '../types';

// Must match the active service worker cache or prefetched tiles won't be reused offline.
const CACHE_NAME = 'streept-map-tiles-v3';
const MAX_TILES = 360;
const PREFETCH_CONCURRENCY = 6;
const ZOOMS = [12, 13, 14, 15, 16];
const TILE_URL = import.meta.env.VITE_MAP_TILE_URL || '/api/map-tile/{z}/{x}/{y}';

function tileXY(location: Location, zoom: number): [number, number] {
  const n = 2 ** zoom;
  const x = Math.max(0, Math.min(n - 1, Math.floor(((location.lng + 180) / 360) * n)));
  const lat = Math.max(-85.05112878, Math.min(85.05112878, location.lat));
  const rad = lat * Math.PI / 180;
  const y = Math.max(0, Math.min(n - 1, Math.floor((1 - Math.log(Math.tan(rad) + 1 / Math.cos(rad)) / Math.PI) / 2 * n)));
  return [x, y];
}

function url(z: number, x: number, y: number): string { return TILE_URL.replace('{z}', String(z)).replace('{x}', String(x)).replace('{y}', String(y)); }
export function sampleRouteIndices(pointCount: number, maxSamples = 72): number[] {
  if (!Number.isFinite(pointCount) || pointCount <= 0 || maxSamples <= 0) return [];
  const count = Math.min(Math.floor(pointCount), Math.floor(maxSamples));
  if (count === 1) return [0];
  return Array.from({ length: count }, (_, index) => Math.round(index * (Math.floor(pointCount) - 1) / (count - 1)));
}


/**
 * Best-effort prefetch of a bounded route corridor. Samples across the entire
 * route (not just its first points) and fetches a small number concurrently so
 * the cache warms quickly without saturating the browser/network.
 */
export async function cacheRouteMapTiles(points: Location[]): Promise<number> {
  if (import.meta.env.VITE_OFFLINE_MAP_CACHE === 'false' || typeof caches === 'undefined' || !points.length) return 0;
  const unique = new Set<string>();
  // Long routes must still cache the destination end. Uniform sampling avoids
  // filling the tile budget around the route origin only.
  for (const index of sampleRouteIndices(points.length, 72)) {
    const point = points[index];
    for (const z of ZOOMS) {
      const [x, y] = tileXY(point, z);
      unique.add(`${z}/${x}/${y}`);
      if (unique.size >= MAX_TILES) break;
    }
    if (unique.size >= MAX_TILES) break;
  }
  try {
    const cache = await caches.open(CACHE_NAME);
    const keys = [...unique];
    let cursor = 0;
    let stored = 0;
    const worker = async () => {
      while (cursor < keys.length) {
        const key = keys[cursor++];
        const [z, x, y] = key.split('/').map(Number);
        const request = new Request(url(z, x, y));
        try {
          if (await cache.match(request)) continue;
          const controller = new AbortController();
          const timeout = setTimeout(() => controller.abort(), 2800);
          try {
            const response = await fetch(request, { signal: controller.signal });
            if (response.ok && response.type !== 'opaque') {
              await cache.put(request, response.clone());
              stored += 1;
            }
          } finally { clearTimeout(timeout); }
        } catch { /* a missing tile must never block route planning */ }
      }
    };
    await Promise.all(Array.from({ length: Math.min(PREFETCH_CONCURRENCY, keys.length) }, worker));
    return stored;
  } catch { return 0; }
}

export async function clearOfflineMapTiles(): Promise<void> {
  if (typeof caches !== 'undefined') await caches.delete(CACHE_NAME);
}
