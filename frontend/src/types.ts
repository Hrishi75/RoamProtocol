export interface Player {
  id: string;
  username: string;
  latitude: number;
  longitude: number;
}

export interface NearbyItem {
  id: string;
  name: string;
  description: string;
  rarity: 'common' | 'uncommon' | 'rare' | 'epic' | 'legendary';
  sprite_name: string;
  latitude: number;
  longitude: number;
  distance_meters: number;
  collectible: boolean;
}

export interface InventoryItem {
  id: string;
  name: string;
  description: string;
  rarity: string;
  sprite_name: string;
  base_value: number;
  attributes: Array<{ trait_type: string; value: string }>;
  collected_at: string;
  collected_latitude: number;
  collected_longitude: number;
}

export interface CollectResponse {
  success: boolean;
  item: InventoryItem;
  message: string;
}

export interface AuthResponse {
  player_id: string;
  token: string;
}

/** WebSocket messages (server -> client) */
export type WsServerMessage =
  | { type: 'spawned'; item_id: string; latitude: number; longitude: number; geohash: string }
  | { type: 'collected'; item_id: string; by_player: string }
  | { type: 'expired'; item_id: string };
