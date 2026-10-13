const CACHE = "streept-shell-v5";
const RUNTIME = "streept-runtime-v3";
const MAP_TILES = "streept-map-tiles-v3";
const SHELL = ["/", "/index.html", "/manifest.webmanifest"];
const MAX_RUNTIME_ENTRIES = 160;
const MAX_MAP_TILES = 420;

async function putBounded(cacheName, request, response, maxEntries) {
  const cache = await caches.open(cacheName);
  await cache.put(request, response);
  const keys = await cache.keys();
  // Cache API preserves insertion order in current browsers. Delete the oldest
  // entries first so live navigation cannot grow the origin cache indefinitely.
  const excess = keys.length - maxEntries;
  if (excess > 0) await Promise.all(keys.slice(0, excess).map((key) => cache.delete(key)));
}

function beginBackgroundRefresh(event, cacheName, request, maxEntries) {
  // Start and register background work synchronously during fetch-event dispatch.
  const refresh = fetch(request).then(async (response) => {
    if (response.ok && response.type !== "opaque") {
      await putBounded(cacheName, request, response.clone(), maxEntries);
    }
    return response;
  }).catch(() => null);
  event.waitUntil(refresh.then(() => undefined));
  return refresh;
}

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL)));
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(caches.keys().then((keys) => Promise.all(
    keys.filter((key) => ![CACHE, RUNTIME, MAP_TILES].includes(key)).map((key) => caches.delete(key))
  )).then(() => self.clients.claim()));
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  const isDocument = request.mode === "navigate" || request.destination === "document";
  const isStatic = ["script", "style", "font", "worker", "manifest"].includes(request.destination);
  const isApiGet = url.origin === self.location.origin && url.pathname.startsWith("/api/");
  const isMapTile = url.origin === self.location.origin && /^\/api\/(map-tile|map-label-tile|imagery-tile)\//.test(url.pathname);

  if (isMapTile) {
    const refresh = beginBackgroundRefresh(event, MAP_TILES, request, MAX_MAP_TILES);
    event.respondWith((async () => {
      const cache = await caches.open(MAP_TILES);
      const cached = await cache.match(request);
      if (cached) return cached;
      return (await refresh) || Response.error();
    })());
    return;
  }

  if (url.origin !== self.location.origin) return;

  if (isDocument) {
    const network = fetch(request).then(async (response) => {
      if (response.ok) {
        await caches.open(CACHE).then((cache) => cache.put(request, response.clone()));
      }
      return response;
    });
    event.respondWith(network.catch(async () => {
      const cache = await caches.open(CACHE);
      return (await cache.match(request)) || (await cache.match("/index.html")) || Response.error();
    }));
    return;
  }

  if (isApiGet) {
    // Cache only successful GET responses; never replace a good cached value
    // with an offline/error envelope returned by an intermediary.
    const refresh = beginBackgroundRefresh(event, RUNTIME, request, MAX_RUNTIME_ENTRIES);
    event.respondWith((async () => {
      const cache = await caches.open(RUNTIME);
      const cached = await cache.match(request);
      if (cached) return cached;
      return (await refresh) || new Response(JSON.stringify({
        success: false, offline: true,
        error: { message: "Offline and no cached response is available." }
      }), { status: 503, headers: { "Content-Type": "application/json" } });
    })());
    return;
  }

  if (isStatic) {
    const refresh = fetch(request).then(async (response) => {
      if (response.ok) await putBounded(RUNTIME, request, response.clone(), MAX_RUNTIME_ENTRIES);
      return response;
    }).catch(() => null);
    event.waitUntil(refresh.then(() => undefined));
    event.respondWith((async () => {
      const cached = await caches.match(request);
      if (cached) return cached;
      return (await refresh) || Response.error();
    })());
  }
});
