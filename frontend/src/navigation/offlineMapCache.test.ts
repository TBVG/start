import { describe, expect, it } from 'vitest';
import { sampleRouteIndices } from './offlineMapCache';

describe('offline route tile coverage', () => {
  it('samples the origin and destination of a long route', () => {
    const indices = sampleRouteIndices(1000, 72);
    expect(indices).toHaveLength(72);
    expect(indices[0]).toBe(0);
    expect(indices[indices.length - 1]).toBe(999);
    expect(new Set(indices).size).toBe(72);
  });

  it('keeps every point when a route is shorter than the sample budget', () => {
    expect(sampleRouteIndices(4, 72)).toEqual([0, 1, 2, 3]);
  });

  it('returns no indices for invalid input', () => {
    expect(sampleRouteIndices(0)).toEqual([]);
    expect(sampleRouteIndices(12, 0)).toEqual([]);
  });
});
