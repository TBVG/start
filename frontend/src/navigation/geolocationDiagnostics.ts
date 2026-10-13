/** Human-readable diagnostics for browser geolocation prerequisites and errors. */
export function geolocationAvailabilityMessage(isSecureContext: boolean, hasGeolocation: boolean): string | null {
  if (!isSecureContext) {
    return 'Location access requires HTTPS or localhost. Open Streept through a secure connection to use live GPS.';
  }
  if (!hasGeolocation) {
    return 'This browser does not provide location services. Try a supported browser or device with location enabled.';
  }
  return null;
}

/** GeolocationPositionError codes: 1 permission denied, 2 unavailable, 3 timeout. */
export function geolocationErrorMessage(code: number): string {
  switch (code) {
    case 1:
      return 'Location permission is blocked. Allow location access for Streept in your browser settings, then reload.';
    case 2:
      return 'Your device could not determine a location. Check device location services and try again.';
    case 3:
      return 'GPS is taking too long to respond. Streept will keep trying to acquire your location.';
    default:
      return 'Live location is unavailable. Check browser permissions and device location services.';
  }
}
