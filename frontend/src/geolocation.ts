export interface Position {
  latitude: number;
  longitude: number;
  accuracy: number;
}

type PositionCallback = (pos: Position) => void;
type ErrorCallback = (err: GeolocationPositionError) => void;

let watchId: number | null = null;

export function startWatching(
  onPosition: PositionCallback,
  onError: ErrorCallback,
): void {
  if (!navigator.geolocation) {
    throw new Error('Geolocation not supported');
  }

  watchId = navigator.geolocation.watchPosition(
    (pos) => {
      onPosition({
        latitude: pos.coords.latitude,
        longitude: pos.coords.longitude,
        accuracy: pos.coords.accuracy,
      });
    },
    onError,
    {
      enableHighAccuracy: true,
      maximumAge: 5000,
      timeout: 10000,
    },
  );
}

export function stopWatching(): void {
  if (watchId !== null) {
    navigator.geolocation.clearWatch(watchId);
    watchId = null;
  }
}
