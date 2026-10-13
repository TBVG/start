import { afterEach, describe, expect, it, vi } from 'vitest';
import { RustNavigationSession } from './navigationSession';

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('Rust navigation session lifecycle', () => {
  it('deletes a server session that finishes starting after local stop', async () => {
    let resolveStart!: (response: Response) => void;
    const fetchMock = vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith('/navigation/session') && init?.method === 'POST') {
        return new Promise<Response>((resolve) => { resolveStart = resolve; });
      }
      return Promise.resolve(new Response(JSON.stringify({ success: true, data: { stopped: true } }), {
        status: 200, headers: { 'Content-Type': 'application/json' },
      }));
    });
    vi.stubGlobal('fetch', fetchMock);

    const session = new RustNavigationSession();
    const starting = session.start(null, null);
    await Promise.resolve();
    session.stop();
    resolveStart(new Response(JSON.stringify({ success: true, data: { session_id: 'late-session' } }), {
      status: 200, headers: { 'Content-Type': 'application/json' },
    }));

    await expect(starting).resolves.toBeUndefined();
    expect(fetchMock).toHaveBeenCalledWith(
      expect.stringContaining('/navigation/session/late-session'),
      expect.objectContaining({ method: 'DELETE', keepalive: true }),
    );
  });

  it('bounds a stalled session-start request', async () => {
    vi.useFakeTimers();
    const fetchMock = vi.fn((_input: RequestInfo | URL, init?: RequestInit) => new Promise<Response>((_resolve, reject) => {
      init?.signal?.addEventListener('abort', () => reject(new DOMException('Aborted', 'AbortError')), { once: true });
    }));
    vi.stubGlobal('fetch', fetchMock);

    const session = new RustNavigationSession();
    const starting = session.start(null, null);
    const rejection = expect(starting).rejects.toThrow();
    await vi.advanceTimersByTimeAsync(5001);
    await rejection;
  });
});
