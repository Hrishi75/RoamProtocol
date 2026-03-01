import { API_BASE } from './config';
import type { AuthResponse, CollectResponse, InventoryItem, NearbyItem } from './types';

function getToken(): string {
  return localStorage.getItem('roam_token') || '';
}

async function fetchApi<T>(path: string, options: RequestInit = {}): Promise<T> {
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...(options.headers as Record<string, string> || {}),
  };

  const token = getToken();
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }

  const res = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers,
  });

  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: res.statusText }));
    throw new Error(body.error || `HTTP ${res.status}`);
  }

  return res.json();
}

export async function registerPlayer(username: string): Promise<AuthResponse> {
  return fetchApi('/auth/register', {
    method: 'POST',
    body: JSON.stringify({ username }),
  });
}

export async function loginPlayer(username: string): Promise<AuthResponse> {
  return fetchApi('/auth/login', {
    method: 'POST',
    body: JSON.stringify({ username }),
  });
}

export async function updatePosition(latitude: number, longitude: number): Promise<void> {
  await fetchApi('/player/position', {
    method: 'POST',
    body: JSON.stringify({ latitude, longitude }),
  });
}

export async function fetchNearbyItems(): Promise<NearbyItem[]> {
  return fetchApi('/items/nearby');
}

export async function collectItem(itemId: string): Promise<CollectResponse> {
  return fetchApi(`/items/collect/${itemId}`, { method: 'POST' });
}

export async function fetchInventory(): Promise<InventoryItem[]> {
  return fetchApi('/inventory');
}
