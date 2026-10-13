import { describe, expect, it } from 'vitest';
import { geolocationAvailabilityMessage, geolocationErrorMessage } from './geolocationDiagnostics';

describe('geolocation diagnostics', () => {
  it('explains insecure contexts before attempting GPS', () => {
    expect(geolocationAvailabilityMessage(false, true)).toMatch(/HTTPS or localhost/i);
  });

  it('explains when browser geolocation is unavailable', () => {
    expect(geolocationAvailabilityMessage(true, false)).toMatch(/does not provide location services/i);
  });

  it('allows secure contexts with geolocation', () => {
    expect(geolocationAvailabilityMessage(true, true)).toBeNull();
  });

  it('gives actionable permission and device error messages', () => {
    expect(geolocationErrorMessage(1)).toMatch(/Allow location access/i);
    expect(geolocationErrorMessage(2)).toMatch(/device location services/i);
    expect(geolocationErrorMessage(3)).toMatch(/keep trying/i);
  });
});
