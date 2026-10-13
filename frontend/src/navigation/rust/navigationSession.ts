import { Location, Report, Route3DHighlight, SceneContext } from '../../types';
import { RustNavigationDecision } from './navigationEngineApi';

const API_BASE_URL = import.meta.env.VITE_API_URL || (typeof window !== 'undefined' ? `${window.location.origin}/api` : 'http://localhost:3001/api');

/**
 * Persistent Rust navigation bridge. The route/scene is sent once; GPS ticks
 * only send changing observations. Requests are latest-wins so a slow network
 * response can never stall or reorder the live navigation UI.
 */
export class RustNavigationSession {
  private sessionId: string | null = null;
  private controller: AbortController | null = null;
  private startController: AbortController | null = null;
  private contextController: AbortController | null = null;
  private generation = 0;
  private contextGeneration = 0;
  private ready: Promise<void> | null = null;

  async start(route: Route3DHighlight | null, scene: SceneContext | null): Promise<void> {
    this.stop();
    const generation = ++this.generation;
    const controller = new AbortController();
    this.startController = controller;
    const ready = (async () => {
      const response = await fetchWithTimeout(`${API_BASE_URL}/navigation/session`, {
        method: 'POST', headers: { 'Content-Type': 'application/json' }, signal: controller.signal,
        body: JSON.stringify({ route, scene, current_way_id: null }),
      }, 5000);
      if (!response.ok) throw new Error(`Rust navigation session unavailable (${response.status})`);
      const payload = await response.json();
      const createdSessionId = payload?.data?.session_id as string | undefined;
      if (generation !== this.generation) {
        // A session can be created server-side after the user has already stopped
        // navigation or switched routes. Dispose it rather than waiting for TTL.
        if (payload?.success && createdSessionId) void this.deleteSession(createdSessionId);
        return;
      }
      if (!payload?.success || !createdSessionId) throw new Error(payload?.error?.message || 'Rust navigation session failed');
      this.sessionId = createdSessionId;
    })();
    this.ready = ready;
    try {
      await ready;
    } catch (error) {
      if (this.ready === ready) this.ready = null;
      throw error;
    } finally {
      if (this.startController === controller) this.startController = null;
    }
  }

  async updateContext(route: Route3DHighlight | null, scene: SceneContext | null): Promise<void> {
    if (this.ready) await this.ready;
    if (!this.sessionId) return;
    this.contextController?.abort();
    const controller = new AbortController();
    this.contextController = controller;
    const generation = ++this.contextGeneration;
    const sessionId = this.sessionId;
    try {
      const response = await fetchWithTimeout(`${API_BASE_URL}/navigation/session/${encodeURIComponent(sessionId)}/context`, {
        method: 'POST', headers: { 'Content-Type': 'application/json' }, signal: controller.signal,
        body: JSON.stringify({ route, scene, current_way_id: null }),
      }, 4000);
      if (generation !== this.contextGeneration || sessionId !== this.sessionId) return;
      if (!response.ok) throw new Error(`Rust navigation context update unavailable (${response.status})`);
      const payload = await response.json();
      if (!payload?.success) throw new Error(payload?.error?.message || 'Rust navigation context update failed');
    } finally {
      if (this.contextController === controller) this.contextController = null;
    }
  }

  async step(input: {
    location: Location | null;
    currentWayId: number | null;
    nextWayId: number | null;
    currentLaneIndex: number | null;
    reports: Array<Pick<Report, 'location' | 'type' | 'confidence'>>;
    trafficVehicles: Array<{ location: Location }>;
    speedMps: number | null;
    headingDegrees: number | null;
    routeReacquire: boolean;
    restrictionProhibited: boolean;
    restrictionConfidence: number;
  }): Promise<RustNavigationDecision | null> {
    if (this.ready) await this.ready;
    if (!this.sessionId) return null;
    this.controller?.abort();
    const controller = new AbortController();
    this.controller = controller;
    const sessionId = this.sessionId;
    const response = await fetchWithTimeout(`${API_BASE_URL}/navigation/session/${encodeURIComponent(sessionId)}/step`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, signal: controller.signal,
      body: JSON.stringify({
        location: input.location,
        current_way_id: input.currentWayId,
        next_way_id: input.nextWayId,
        current_lane_index: input.currentLaneIndex,
        reports: input.reports.slice(-256).map((report) => ({ location: report.location, type: report.type, confidence: report.confidence ?? null })),
        traffic_vehicles: input.trafficVehicles.slice(-1024),
        speed_mps: input.speedMps,
        heading_degrees: input.headingDegrees,
        route_reacquire: input.routeReacquire,
        restriction_prohibited: input.restrictionProhibited,
        restriction_confidence: input.restrictionConfidence,
      }),
    }, 2500, controller.signal);
    if (!response.ok) throw new Error(`Rust navigation session step unavailable (${response.status})`);
    const payload = await response.json();
    if (!payload?.success || !payload?.data) throw new Error(payload?.error?.message || 'Rust navigation session step failed');
    return payload.data as RustNavigationDecision;
  }

  stop(): void {
    this.generation += 1;
    this.contextGeneration += 1;
    this.startController?.abort();
    this.startController = null;
    this.contextController?.abort();
    this.contextController = null;
    this.controller?.abort();
    this.controller = null;
    const sessionId = this.sessionId;
    this.ready = null;
    this.sessionId = null;
    if (sessionId) void this.deleteSession(sessionId);
  }

  private deleteSession(sessionId: string): Promise<void> {
    // Best-effort cleanup. keepalive lets teardown finish while React unmounts.
    return fetch(`${API_BASE_URL}/navigation/session/${encodeURIComponent(sessionId)}`, {
      method: 'DELETE', keepalive: true,
    }).then(() => undefined).catch(() => undefined);
  }
}

/** Abort a request that stalls, while still allowing its owner to cancel it. */
async function fetchWithTimeout(
  input: RequestInfo | URL,
  init: RequestInit,
  timeoutMs: number,
  parentSignal?: AbortSignal,
): Promise<Response> {
  const controller = new AbortController();
  // start() and updateContext() pass their controller through init.signal;
  // step() passes it explicitly. Preserve both forms so stop()/latest-wins
  // actually cancels the underlying fetch rather than only changing local state.
  const ownerSignal = parentSignal ?? init.signal ?? undefined;
  const abortFromParent = () => controller.abort();
  if (ownerSignal?.aborted) controller.abort();
  else ownerSignal?.addEventListener('abort', abortFromParent, { once: true });
  const timer = globalThis.setTimeout(() => controller.abort(), timeoutMs);
  try {
    return await fetch(input, { ...init, signal: controller.signal });
  } finally {
    globalThis.clearTimeout(timer);
    ownerSignal?.removeEventListener('abort', abortFromParent);
  }
}
