import { initMap, updatePlayerPosition } from './map';
import { startWatching } from './geolocation';
import type { Position } from './geolocation';
import { initWebSocket, sendPositionUpdate } from './ws';
import { fetchNearbyItems, registerPlayer, loginPlayer, updatePosition } from './api';
import { updateItemMarkers, removeItemMarker } from './items';
import { initInventoryPanel } from './inventory';
import { POLL_INTERVAL_MS } from './config';
import type { WsServerMessage } from './types';
import './style.css';

// Initialize map immediately so the user sees something
initMap('map');
initInventoryPanel();

const statusEl = document.getElementById('status')!;
const itemCountEl = document.getElementById('item-count')!;

// Defer auth so the browser has time to paint the map first
setTimeout(() => {
  authenticate().then((token) => {
    if (token) {
      startGame(token);
    }
  });
}, 100);

async function authenticate(): Promise<string | null> {
  const token = localStorage.getItem('roam_token');

  if (token) {
    return token;
  }

  const username = prompt('Choose a username:');
  if (!username) {
    statusEl.textContent = 'Username required to play';
    return null;
  }

  try {
    const auth = await loginPlayer(username).catch(() =>
      registerPlayer(username),
    );
    localStorage.setItem('roam_token', auth.token);
    localStorage.setItem('roam_player_id', auth.player_id);
    return auth.token;
  } catch (e) {
    statusEl.textContent = 'Cannot connect to server. Start the backend first.';
    console.error('Auth error:', e);
    return null;
  }
}

function startGame(token: string) {
  statusEl.textContent = 'Locating...';
  let lastPosition: Position | null = null;

  startWatching(
    (pos) => {
      lastPosition = pos;
      updatePlayerPosition(pos.latitude, pos.longitude);
      sendPositionUpdate(pos.latitude, pos.longitude);
      updatePosition(pos.latitude, pos.longitude).catch(() => {});
      statusEl.textContent = `GPS: ${pos.latitude.toFixed(5)}, ${pos.longitude.toFixed(5)}`;
    },
    (err) => {
      console.error('Geolocation error:', err);
      statusEl.textContent = 'Location access required to play';
    },
  );

  initWebSocket(token, (msg: WsServerMessage) => {
    if (msg.type === 'collected') {
      removeItemMarker(msg.item_id);
    }
    if (lastPosition) {
      fetchNearbyItems()
        .then((items) => {
          updateItemMarkers(items);
          itemCountEl.textContent = `${items.length} items nearby`;
        })
        .catch(() => {});
    }
  });

  setInterval(async () => {
    if (lastPosition) {
      try {
        const items = await fetchNearbyItems();
        updateItemMarkers(items);
        itemCountEl.textContent = items.length > 0 ? `${items.length} items nearby` : '';
      } catch {
        // Backend might be down
      }
    }
  }, POLL_INTERVAL_MS);
}
