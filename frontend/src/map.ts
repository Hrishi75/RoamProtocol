import * as L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import { VISIBILITY_RADIUS, COLLECTION_RADIUS } from './config';

let map: L.Map;
let playerMarker: L.CircleMarker;
let visibilityCircle: L.Circle;
let collectionCircle: L.Circle;

export function initMap(containerId: string): L.Map {
  map = L.map(containerId, {
    zoomControl: true,
    attributionControl: true,
  }).setView([0, 0], 18);

  L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
    maxZoom: 20,
    attribution: '&copy; OpenStreetMap contributors',
  }).addTo(map);

  return map;
}

export function updatePlayerPosition(lat: number, lng: number): void {
  const latlng = L.latLng(lat, lng);

  if (!playerMarker) {
    // Blue dot for player
    playerMarker = L.circleMarker(latlng, {
      radius: 10,
      color: '#4A90D9',
      fillColor: '#4A90D9',
      fillOpacity: 0.9,
      weight: 3,
    }).addTo(map);

    // Visibility radius (items visible within this range)
    visibilityCircle = L.circle(latlng, {
      radius: VISIBILITY_RADIUS,
      color: '#4A90D9',
      fillColor: '#4A90D9',
      fillOpacity: 0.05,
      weight: 1,
      dashArray: '5, 10',
    }).addTo(map);

    // Collection radius (must be within this range to collect)
    collectionCircle = L.circle(latlng, {
      radius: COLLECTION_RADIUS,
      color: '#2ECC71',
      fillColor: '#2ECC71',
      fillOpacity: 0.1,
      weight: 2,
    }).addTo(map);

    map.setView(latlng, 18);
  } else {
    playerMarker.setLatLng(latlng);
    visibilityCircle.setLatLng(latlng);
    collectionCircle.setLatLng(latlng);
  }
}

export function getMap(): L.Map {
  return map;
}
