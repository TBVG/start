import axios from 'axios';
import { Location, Route3DHighlight, ParkingLot, ParkedCar, Report, Billboard, GeocodeResult, SceneContext, TrafficVehicle } from '../types';
import { readStoredRoute, writeStoredRoute, readStoredScene, writeStoredScene, readOfflineTrip, writeOfflineTrip } from '../navigation/offlineStore';
import { SceneBubbleCache, sceneCacheKey, expandScenePrefetchLocations } from '../navigation/sceneStreaming';
import { DEFAULT_SCENE_TILE_ZOOM, sceneTileAddress } from '../navigation/sceneTileAddress';

const API_BASE_URL = import.meta.env.VITE_API_URL || (typeof window !== 'undefined' ? `${window.location.origin}/api` : 'http://localhost:3001/api');

/** WebSocket endpoint used for live reports/parking updates. */
export const getWebSocketUrl = (): string => {
  const configured = import.meta.env.VITE_WS_URL?.trim();
  if (configured) return configured;

  // The bundled nginx exposes the socket publicly as /ws while the Axum
  // backend exposes it as /api/ws. When the API is same-origin we must use
  // nginx's public path; when VITE_API_URL points directly at the backend
  // during local development we must include the backend /api prefix.
  try {
    const apiUrl = new URL(API_BASE_URL);
    const browserOrigin = typeof window !== 'undefined' ? window.location.origin : '';
    const isSameOrigin = browserOrigin && apiUrl.origin === browserOrigin;
    apiUrl.protocol = apiUrl.protocol === 'https:' ? 'wss:' : 'ws:';
    apiUrl.pathname = isSameOrigin ? '/ws' : '/api/ws';
    apiUrl.search = '';
    apiUrl.hash = '';
    return apiUrl.toString();
  } catch {
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    return `${protocol}//${window.location.host}/ws`;
  }
};
const GUEST_ID_STORAGE_KEY = 'streept_guest_id';

/** Creates a local anonymous identity so app features that need a user id
 * (parking check-ins, report voting, etc.) still work without accounts. */
export const getGuestId = (): string => {
  const existing = localStorage.getItem(GUEST_ID_STORAGE_KEY);
  if (existing) return existing;

  const id = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
    ? crypto.randomUUID()
    : `guest-${Date.now()}-${Math.random().toString(36).slice(2)}`;
  localStorage.setItem(GUEST_ID_STORAGE_KEY, id);
  return id;
};

const api = axios.create({
  baseURL: API_BASE_URL,
  timeout: 12000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// The app is intentionally account-free. Send a stable anonymous id so
// per-user features can still distinguish this browser from other browsers.
api.interceptors.request.use((config) => {
  config.headers = config.headers || {};
  config.headers['X-Guest-ID'] = getGuestId();
  config.headers['X-Client-Request-ID'] = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function' ? crypto.randomUUID() : `req-${Date.now()}`;
  return config;
});


export const getNavigationProductIntelligence = async (payload: unknown): Promise<import('../navigation/productIntelligence').ProductIntelligenceResponse> => {
  const response = await api.post('/navigation/product-intelligence', payload, { timeout: 1800 });
  if (response.data?.success && response.data?.data) return response.data.data;
  throw new Error(response.data?.error?.message || 'Navigation intelligence unavailable');
};

export const getParking = async (destination: Location): Promise<ParkingLot[]> => {
  const response = await api.get(`/parking?destination=${destination.lat},${destination.lng}`);
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to get parking');
};

// These three are called automatically by the app's GPS-based parking
// detection (see NavigationView.tsx) — there's no manual "reserve a spot"
// action anymore. checkinParking marks the current user as parked at a
// lot (incrementing its occupied count); checkoutParking marks them as
// having left; parkingHeartbeat keeps a check-in alive while stationary.

export const getParkedCars = async (location: Location, radius: number = 1200): Promise<ParkedCar[]> => {
  const response = await api.get(`/parking/cars?lat=${location.lat}&lng=${location.lng}&radius=${radius}`);
  if (response.data?.success && Array.isArray(response.data?.data)) return response.data.data;
  throw new Error(response.data?.error?.message || 'Failed to get parked cars');
};

export const checkinParking = async (
  lotId: string,
  location?: Location
): Promise<{ success: boolean; data?: ParkingLot; error?: { error: string; message: string } }> => {
  const response = await api.post('/parking/checkin', { lot_id: lotId, location });
  return response.data;
};

export const parkingHeartbeat = async (location?: Location): Promise<{
  success: boolean;
  error?: { error: string; message: string };
}> => {
  const response = await api.post('/parking/heartbeat', { location });
  return response.data;
};

export const checkoutParking = async (): Promise<{
  success: boolean;
  error?: { error: string; message: string };
}> => {
  const response = await api.post('/parking/checkout');
  return response.data;
};

export const getLiveTraffic = async (location: Location, radius: number = 2500): Promise<Report[]> => {
  const response = await api.get(`/traffic?lat=${location.lat}&lng=${location.lng}&radius=${radius}`, { timeout: 8000 });
  if (response.data?.success && Array.isArray(response.data?.data)) return response.data.data;
  throw new Error(response.data?.error?.message || 'Failed to get live traffic');
};

export const getLiveTrafficVehicles = async (location: Location, radius: number = 2500): Promise<TrafficVehicle[]> => {
  const response = await api.get(`/traffic/vehicles?lat=${location.lat}&lng=${location.lng}&radius=${radius}`, { timeout: 8000 });
  if (response.data?.success && Array.isArray(response.data?.data)) return response.data.data;
  throw new Error(response.data?.error?.message || 'Failed to get live traffic vehicles');
};

export const getReports = async (location: Location, radius: number = 1000): Promise<Report[]> => {
  const response = await api.get(`/reports?lat=${location.lat}&lng=${location.lng}&radius=${radius}`);
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to get reports');
};

export const createReport = async (
  type: string,
  location: Location,
  photoUrl?: string,
  expiresInMinutes?: number,
  clientReportId?: string
): Promise<Report> => {
  const response = await api.post('/reports', {
    type,
    location,
    photo_url: photoUrl,
    expires_in_minutes: expiresInMinutes,
    client_report_id: clientReportId,
  });
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to create report');
};

export const confirmReport = async (reportId: string): Promise<Report> => {
  const response = await api.post(`/reports/${reportId}/confirm`);
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to confirm report');
};

export const dismissReport = async (reportId: string): Promise<Report> => {
  const response = await api.post(`/reports/${reportId}/dismiss`);
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to dismiss report');
};

export const getBillboards = async (location: Location, radius: number = 1000): Promise<Billboard[]> => {
  const response = await api.get(`/billboards?lat=${location.lat}&lng=${location.lng}&radius=${radius}`);
  if (response.data.success) {
    return response.data.data;
  }
  throw new Error(response.data.error?.message || 'Failed to get billboards');
};


const sleep = (ms: number) => new Promise((resolve) => window.setTimeout(resolve, ms));

async function getWithRetry<T>(request: () => Promise<{ data: T }>, attempts = 2): Promise<T> {
  let lastError: unknown;
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    try {
      const response = await request();
      return response.data;
    } catch (error) {
      lastError = error;
      if (attempt + 1 < attempts) await sleep(250 * (attempt + 1));
    }
  }
  throw lastError instanceof Error ? lastError : new Error('Network request failed');
}

const ROUTE_CACHE_KEY = 'streept_route_cache_v3';
const ROUTE_CACHE_TTL_MS = 24 * 60 * 60 * 1000;
const ROUTE_CACHE_MAX_ENTRIES = 24;

const routeCacheKey = (from: Location, to: Location): string => {
  const round = (value: number) => Math.round(value * 10_000) / 10_000;
  return `${round(from.lat)},${round(from.lng)}>${round(to.lat)},${round(to.lng)}`;
};
const parseCacheKey = (key: string): { from: Location; to: Location } => {
  const [a, b] = key.split('>');
  const [flat, flng] = (a || '').split(',').map(Number);
  const [tlat, tlng] = (b || '').split(',').map(Number);
  return { from: { lat: flat, lng: flng }, to: { lat: tlat, lng: tlng } };
};

const isRealRoutedGeometry = (route: Route3DHighlight): boolean => {
  if (!route || route.provider !== 'osrm') return false;
  const points = route.segments?.flatMap((segment) => segment?.coords ?? []) ?? [];
  return points.length >= 2 && points.every((point) =>
    Number.isFinite(point?.lat) && Number.isFinite(point?.lng) &&
    Math.abs(point.lat) <= 90 && Math.abs(point.lng) <= 180
  );
};

const filterRealRoutes = (routes: Route3DHighlight[]): Route3DHighlight[] =>
  routes.filter(isRealRoutedGeometry);

const readRouteCache = (key: string): Route3DHighlight[] | null => {
  try {
    const raw = localStorage.getItem(ROUTE_CACHE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Record<string, { savedAt: number; routes: Route3DHighlight[]; from?: Location; to?: Location }>;
    const entry = parsed[key];
    if (!entry || Date.now() - entry.savedAt > ROUTE_CACHE_TTL_MS || !Array.isArray(entry.routes) || entry.routes.length === 0) return null;
    const routes = filterRealRoutes(entry.routes);
    return routes.length ? routes : null;
  } catch {
    return null;
  }
};

const writeRouteCache = (key: string, routes: Route3DHighlight[]): void => {
  try {
    const raw = localStorage.getItem(ROUTE_CACHE_KEY);
    const parsed = raw ? JSON.parse(raw) as Record<string, { savedAt: number; routes: Route3DHighlight[]; from?: Location; to?: Location }> : {};
    parsed[key] = { savedAt: Date.now(), routes, from: parseCacheKey(key).from, to: parseCacheKey(key).to };
    const entries = Object.entries(parsed).sort((a, b) => b[1].savedAt - a[1].savedAt).slice(0, ROUTE_CACHE_MAX_ENTRIES);
    localStorage.setItem(ROUTE_CACHE_KEY, JSON.stringify(Object.fromEntries(entries)));
  } catch {
    // Cache is an optimization, never a reason to fail routing.
  }
};

const readNearestCachedRoute = (from: Location, to: Location): Route3DHighlight[] | null => {
  try {
    const raw = localStorage.getItem(ROUTE_CACHE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Record<string, { savedAt: number; routes: Route3DHighlight[]; from?: Location; to?: Location }>;
    let best: { score: number; routes: Route3DHighlight[] } | null = null;
    for (const entry of Object.values(parsed)) {
      if (!entry?.routes?.length || !entry.from || !entry.to) continue;
      const age = Date.now() - entry.savedAt;
      if (age > ROUTE_CACHE_TTL_MS) continue;
      const dFrom = Math.hypot(entry.from.lat - from.lat, entry.from.lng - from.lng);
      const dTo = Math.hypot(entry.to.lat - to.lat, entry.to.lng - to.lng);
      const score = dFrom + dTo;
      if (!best || score < best.score) best = { score, routes: entry.routes };
    }
    return best && best.score < 0.08 ? best.routes : null;
  } catch {
    return null;
  }
};


export interface OfflineTripPlan {
  version: number;
  scope: string;
  from: Location;
  to: Location;
  distance_km: number;
  providers: { routing: string; scene: string; traffic: string };
  note: string;
}

export const getOfflineTripPlan = async (from: Location, to: Location): Promise<OfflineTripPlan> => {
  const response = await api.get(`/offline/plan?from=${encodeURIComponent(`${from.lat},${from.lng}`)}&to=${encodeURIComponent(`${to.lat},${to.lng}`)}`, { timeout: 7000 });
  if (response.data?.success && response.data?.data) return response.data.data as OfflineTripPlan;
  throw new Error(response.data?.error?.message || 'Offline trip preparation is unavailable.');
};

export const prepareOfflineTrip = async (from: Location, to: Location): Promise<void> => {
  const routes = await getRoute(from, to);
  const sceneLocations = routes
    .flatMap((route) => route.maneuvers)
    .map((maneuver) => maneuver.location)
    .slice(0, 18);
  const scenes: Record<string, SceneContext> = {};
  // Prepare scenes with bounded parallelism instead of serially waiting on up to
  // 18 network round-trips. Offline prep remains best-effort and never blocks
  // navigation itself; the route is persisted even when scene tiles are absent.
  let cursor = 0;
  const worker = async () => {
    while (cursor < sceneLocations.length) {
      const location = sceneLocations[cursor++];
      try {
        const scene = await getSceneContext(location);
        scenes[sceneCacheKey(location, 220)] = scene;
      } catch {
        // Missing one scene must not prevent caching the rest of the trip.
      }
    }
  };
  await Promise.all(Array.from({ length: Math.min(4, sceneLocations.length) }, worker));
  await writeOfflineTrip(from, to, routes, scenes);
};

export const readPreparedOfflineTrip = async (from: Location, to: Location) =>
  readOfflineTrip(from, to, 24 * 60 * 60 * 1000);

/**
 * Browser-side emergency route path. Some local Docker setups can serve the UI
 * while the backend container cannot reach public routing services (DNS, TLS,
 * firewall, or provider outage). Try the same OSRM-compatible providers from the
 * browser before declaring the trip unavailable. This remains real provider
 * geometry; it never fabricates a straight-line driving route.
 */
const getDirectProviderRoute = async (from: Location, to: Location): Promise<Route3DHighlight[]> => {
  const path = `/route/v1/driving/${from.lng},${from.lat};${to.lng},${to.lat}?overview=full&geometries=geojson&steps=true&alternatives=1`;
  const providers = [
    'https://router.project-osrm.org',
    'https://routing.openstreetmap.de/routed-car',
  ];
  const attempts = providers.map(async (provider) => {
    const response = await axios.get(`${provider}${path}`, {
      timeout: 9000,
      headers: { Accept: 'application/json' },
    });
    const payload = response.data;
    if (payload?.code !== 'Ok' || !Array.isArray(payload.routes)) {
      throw new Error(`Routing provider ${provider} returned no route (${String(payload?.code ?? 'invalid response')}).`);
    }
    const routes: Route3DHighlight[] = payload.routes.map((route: any): Route3DHighlight | null => {
      const coordinates = route?.geometry?.coordinates;
      if (!Array.isArray(coordinates) || coordinates.length < 2) return null;
      const coords = coordinates.map((point: unknown) => {
        if (!Array.isArray(point) || !Number.isFinite(point[0]) || !Number.isFinite(point[1])) return null;
        return { lng: Number(point[0]), lat: Number(point[1]), alt: 0 };
      });
      const validCoords = coords.filter((point): point is { lng: number; lat: number; alt: number } => point !== null);
      if (validCoords.length !== coords.length || validCoords.length < 2) return null;
      const maneuvers = (Array.isArray(route.legs) ? route.legs : []).flatMap((leg: any) =>
        (Array.isArray(leg?.steps) ? leg.steps : []).flatMap((step: any) => {
          const m = step?.maneuver;
          if (!Array.isArray(m?.location) || !Number.isFinite(m.location[0]) || !Number.isFinite(m.location[1])) return [];
          const type = typeof m.type === 'string' ? m.type : 'continue';
          const modifier = typeof m.modifier === 'string' ? m.modifier : null;
          const road = typeof step.name === 'string' && step.name.trim() ? ` onto ${step.name}` : '';
          return [{
            type,
            modifier,
            location: { lng: Number(m.location[0]), lat: Number(m.location[1]) },
            bearing_before: Number.isFinite(m.bearing_before) ? Number(m.bearing_before) : 0,
            instruction: `${type}${modifier ? ` ${modifier}` : ''}${road}`,
            is_complex: /roundabout|fork|merge|uturn|rotary|motorway/i.test(`${type} ${modifier ?? ''}`),
          }];
        })
      );
      return {
        provider: 'osrm',
        segments: [{ coords: validCoords, is_highlighted: true, color: '#0000FF', lane_index: null }],
        maneuvers,
        duration_seconds: Number.isFinite(route.duration) ? Number(route.duration) : null,
        distance_meters: Number.isFinite(route.distance) ? Number(route.distance) : null,
      };
    }).filter((route: Route3DHighlight | null): route is Route3DHighlight => route !== null);
    if (!routes.length || !isRealRoutedGeometry(routes[0])) throw new Error(`Routing provider ${provider} returned unusable geometry.`);
    return routes;
  });
  const settled = await Promise.allSettled(attempts);
  const success = settled.find((result): result is PromiseFulfilledResult<Route3DHighlight[]> => result.status === 'fulfilled');
  if (success) return success.value;
  const reasons = settled.map((result) => result.status === 'rejected' ? (result.reason instanceof Error ? result.reason.message : String(result.reason)) : '').filter(Boolean);
  throw new Error(`Direct routing fallback failed: ${reasons.join(' | ')}`);
};

export const getRoute = async (from: Location, to: Location): Promise<Route3DHighlight[]> => {
  const key = routeCacheKey(from, to);
  const cached = readRouteCache(key);
  if (cached) return cached;
  // IndexedDB survives larger route payloads better than localStorage and
  // remains available when the network is unavailable. LocalStorage remains
  // the synchronous fast path above.
  const persisted = await readStoredRoute(key, ROUTE_CACHE_TTL_MS);
  if (persisted) {
    writeRouteCache(key, persisted);
    return persisted;
  }

  let backendError: unknown = null;
  try {
    const response = await api.get(`/route?from=${encodeURIComponent(`${from.lat},${from.lng}`)}&to=${encodeURIComponent(`${to.lat},${to.lng}`)}`, { timeout: 25000 });
    if (response.data?.success && Array.isArray(response.data?.data?.routes) && response.data.data.routes.length) {
      const routes = filterRealRoutes(response.data.data.routes);
      if (!routes.length) throw new Error('Routing service returned geometry without a trusted routing provider.');
      writeRouteCache(key, routes);
      void writeStoredRoute(key, from, to, routes);
      return routes;
    }
    backendError = new Error(response.data?.error?.message || 'The routing service returned no route');
  } catch (error) {
    backendError = error;
  }

  // If the backend's upstream requests fail, try routing directly from the
  // browser. This covers Docker/backend egress failures without changing the
  // backend contract or pretending a straight line is a drivable route.
  try {
    const directRoutes = await getDirectProviderRoute(from, to);
    writeRouteCache(key, directRoutes);
    void writeStoredRoute(key, from, to, directRoutes);
    return directRoutes;
  } catch (directError) {
    const backendMessage = backendError instanceof Error ? backendError.message : String(backendError ?? 'backend route failed');
    const directMessage = directError instanceof Error ? directError.message : String(directError);
    backendError = new Error(`${backendMessage}. Browser fallback: ${directMessage}`);
  }

  // Last-resort offline continuity: when both network routing paths are
  // unavailable, reuse a recent route only when both endpoints are still
  // geographically close. This keeps a transient outage from destroying a
  // usable trip while avoiding a wildly stale route for an unrelated trip.
  const nearbyCached = readNearestCachedRoute(from, to);
  if (nearbyCached) {
    const routes = filterRealRoutes(nearbyCached);
    if (routes.length) return routes;
  }
  const persistedNearby = await readStoredRoute(key, ROUTE_CACHE_TTL_MS);
  if (persistedNearby) {
    const routes = filterRealRoutes(persistedNearby);
    if (routes.length) return routes;
  }

  const message = backendError instanceof Error ? backendError.message : 'Failed to get route';
  throw new Error(message);
};

const sceneCache = new SceneBubbleCache();

const readScenePayload = (payload: any): SceneContext | null => {
  if (payload?.success && payload?.data) return payload.data as SceneContext;
  if (payload?.roads || payload?.buildings || payload?.signals) return payload as SceneContext;
  return null;
};

const fetchSceneTile = async (location: Location): Promise<SceneContext | null> => {
  const address = sceneTileAddress(location, DEFAULT_SCENE_TILE_ZOOM);
  if (!address) return null;

  // Optional immutable object-store/CDN delivery. The URL is a template so
  // Cloud Storage, S3, a CDN, or a self-hosted static bucket can all work.
  const cdnTemplate = import.meta.env.VITE_SCENE_TILE_URL;
  if (cdnTemplate) {
    try {
      const url = cdnTemplate.replace('{z}', String(DEFAULT_SCENE_TILE_ZOOM))
        .replace('{x}', address.split('/')[1]).replace('{y}', address.split('/')[2]);
      const payload = await getWithRetry(() => axios.get(url, { timeout: 7000 }), 1);
      const scene = readScenePayload(payload);
      if (scene) return scene;
    } catch {
      // Fall through to the API-hosted tile and then development fallback.
    }
  }

  try {
    const payload = await getWithRetry(() => api.get(`/scene-tile?lat=${location.lat}&lng=${location.lng}&zoom=${DEFAULT_SCENE_TILE_ZOOM}`, { timeout: 7000 }), 1);
    return readScenePayload(payload);
  } catch {
    return null;
  }
};

export const getSceneContext = async (location: Location, radius: number = 220): Promise<SceneContext> => {
  const key = sceneCacheKey(location, radius);
  const cached = sceneCache.get(key);
  if (cached) return cached;
  const persisted = await readStoredScene(key, 10 * 60 * 1000);
  if (persisted) {
    sceneCache.set(key, persisted);
    return persisted;
  }

  const tile = await fetchSceneTile(location);
  if (tile) {
    sceneCache.set(key, tile);
    void writeStoredScene(key, tile);
    return tile;
  }

  const response = await getWithRetry(() => api.get(`/scene-context?lat=${location.lat}&lng=${location.lng}&radius=${radius}`, { timeout: 11000 }), 2);
  const scene = readScenePayload(response);
  if (scene) {
    sceneCache.set(key, scene);
    void writeStoredScene(key, scene);
    return scene;
  }
  const error = (response as { error?: { message?: string } } | null)?.error;
  throw new Error(error?.message || 'Failed to load immersive scene');
};

export const prefetchSceneContext = (locations: Location[], radius: number = 220): void => {
  const expanded = expandScenePrefetchLocations(locations.slice(0, 3), Math.min(radius, 220));
  const unique = new Map<string, Location>();
  for (const location of expanded) unique.set(sceneCacheKey(location, radius), location);
  for (const location of [...unique.values()].slice(0, 12)) {
    getSceneContext(location, radius).catch(() => {
      // Prefetch is opportunistic. The immersive view retries on demand.
    });
  }
};

export const searchPlaces = async (query: string, near?: Location): Promise<GeocodeResult[]> => {
  const params = new URLSearchParams({ q: query });
  if (near) { params.set('lat', String(near.lat)); params.set('lng', String(near.lng)); }
  const response = await api.get(`/geocode?${params.toString()}`);
  if (response.data?.success && Array.isArray(response.data.data)) return response.data.data;
  throw new Error(response.data?.error?.message || 'Search service unavailable');
};

// Recent destinations — purely client-side (localStorage), no backend
// involved. Capped at a handful of entries so the dropdown stays scannable
// and doesn't grow forever.
const RECENT_DESTINATIONS_KEY = 'streept_recent_destinations';
const MAX_RECENT_DESTINATIONS = 6;

export const getRecentDestinations = (): GeocodeResult[] => {
  try {
    const raw = localStorage.getItem(RECENT_DESTINATIONS_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
};

export const addRecentDestination = (result: GeocodeResult): void => {
  try {
    const existing = getRecentDestinations().filter((r) => r.display_name !== result.display_name);
    const updated = [result, ...existing].slice(0, MAX_RECENT_DESTINATIONS);
    localStorage.setItem(RECENT_DESTINATIONS_KEY, JSON.stringify(updated));
  } catch {
    // localStorage can throw (private browsing, quota) — recents are a
    // convenience, not worth surfacing an error for.
  }
};

