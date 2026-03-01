import { fetchInventory } from './api';
import type { InventoryItem } from './types';

const RARITY_COLORS: Record<string, string> = {
  common: '#AAAAAA',
  uncommon: '#1EFF00',
  rare: '#0070FF',
  epic: '#A335EE',
  legendary: '#FF8000',
};

let isOpen = false;

export function initInventoryPanel(): void {
  const btn = document.getElementById('inventory-btn');
  btn?.addEventListener('click', toggleInventory);
}

async function toggleInventory(): Promise<void> {
  const panel = document.getElementById('inventory-panel');
  if (!panel) return;

  isOpen = !isOpen;

  if (isOpen) {
    panel.classList.remove('hidden');
    panel.innerHTML = '<div class="inv-loading">Loading...</div>';

    try {
      const items = await fetchInventory();
      renderInventory(panel, items);
    } catch (e) {
      panel.innerHTML = '<div class="inv-loading">Failed to load inventory</div>';
    }
  } else {
    panel.classList.add('hidden');
  }
}

function renderInventory(panel: HTMLElement, items: InventoryItem[]): void {
  if (items.length === 0) {
    panel.innerHTML = `
      <div class="inv-header">
        <h2>Inventory</h2>
        <button class="inv-close">&times;</button>
      </div>
      <div class="inv-empty">No items collected yet. Explore the map!</div>
    `;
  } else {
    panel.innerHTML = `
      <div class="inv-header">
        <h2>Inventory (${items.length})</h2>
        <button class="inv-close">&times;</button>
      </div>
      <div class="inv-list">
        ${items
          .map(
            (item) => `
          <div class="inv-item rarity-${item.rarity}">
            <div class="inv-item-dot" style="background: ${RARITY_COLORS[item.rarity] || '#fff'}"></div>
            <div class="inv-item-info">
              <strong style="color: ${RARITY_COLORS[item.rarity] || '#fff'}">${item.name}</strong>
              <small>${item.description}</small>
              <span class="inv-item-rarity">${item.rarity} &middot; ${item.base_value} pts</span>
            </div>
          </div>
        `,
          )
          .join('')}
      </div>
    `;
  }

  panel.querySelector('.inv-close')?.addEventListener('click', () => {
    isOpen = false;
    panel.classList.add('hidden');
  });
}
