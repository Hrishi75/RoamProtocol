import * as L from 'leaflet';
import type { NearbyItem } from './types';
import { getMap } from './map';
import { collectItem } from './api';

const itemMarkers = new Map<string, L.Marker>();

const RARITY_COLORS: Record<string, string> = {
  common: '#AAAAAA',
  uncommon: '#1EFF00',
  rare: '#0070FF',
  epic: '#A335EE',
  legendary: '#FF8000',
};

function createItemIcon(item: NearbyItem): L.DivIcon {
  const color = RARITY_COLORS[item.rarity] || '#FFFFFF';
  const pulse = item.collectible ? 'pulse' : '';
  return L.divIcon({
    className: `item-marker ${pulse}`,
    html: `<div class="item-dot" style="
      background: ${color};
      box-shadow: 0 0 10px ${color};
      width: ${item.collectible ? 20 : 14}px;
      height: ${item.collectible ? 20 : 14}px;
      border-radius: 50%;
      border: 2px solid white;
      cursor: ${item.collectible ? 'pointer' : 'default'};
    "></div>`,
    iconSize: [20, 20],
    iconAnchor: [10, 10],
  });
}

export function updateItemMarkers(items: NearbyItem[]): void {
  const map = getMap();
  const currentIds = new Set(items.map((i) => i.id));

  // Remove markers for items no longer nearby
  for (const [id, marker] of itemMarkers) {
    if (!currentIds.has(id)) {
      map.removeLayer(marker);
      itemMarkers.delete(id);
    }
  }

  // Add/update markers
  for (const item of items) {
    if (itemMarkers.has(item.id)) {
      const marker = itemMarkers.get(item.id)!;
      marker.setIcon(createItemIcon(item));
    } else {
      const marker = L.marker([item.latitude, item.longitude], {
        icon: createItemIcon(item),
      })
        .addTo(map)
        .bindPopup(
          `<strong style="color: ${RARITY_COLORS[item.rarity]}">${item.name}</strong>
          <br>${item.description}
          <br><em>${item.rarity}</em> - ${Math.round(item.distance_meters)}m away
          ${
            item.collectible
              ? '<br><button class="collect-btn" data-id="' +
                item.id +
                '">Collect!</button>'
              : '<br><small>Get closer to collect</small>'
          }`,
        );

      marker.on('popupopen', () => {
        const btn = document.querySelector(
          `.collect-btn[data-id="${item.id}"]`,
        );
        btn?.addEventListener('click', () => handleCollect(item.id));
      });

      itemMarkers.set(item.id, marker);
    }
  }
}

export function removeItemMarker(itemId: string): void {
  const marker = itemMarkers.get(itemId);
  if (marker) {
    getMap().removeLayer(marker);
    itemMarkers.delete(itemId);
  }
}

async function handleCollect(itemId: string): Promise<void> {
  try {
    const result = await collectItem(itemId);
    if (result.success) {
      removeItemMarker(itemId);
      showCollectionToast(result.item.name, result.item.rarity);
    }
  } catch (err) {
    console.error('Collection failed:', err);
  }
}

function showCollectionToast(name: string, rarity: string): void {
  const toast = document.createElement('div');
  toast.className = `collect-toast rarity-${rarity}`;
  toast.textContent = `Collected: ${name}!`;
  document.body.appendChild(toast);
  setTimeout(() => toast.remove(), 3000);
}
