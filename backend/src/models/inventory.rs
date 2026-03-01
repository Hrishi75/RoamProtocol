use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InventoryEntry {
    pub id: String,
    pub player_id: String,
    pub template_id: i64,
    pub spawned_item_id: String,
    pub collected_at: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub sprite_name: String,
    pub base_value: i64,
    pub attributes: serde_json::Value,
    pub collected_at: String,
    pub collected_latitude: f64,
    pub collected_longitude: f64,
}
