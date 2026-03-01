use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ItemTemplate {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub sprite_name: String,
    pub base_value: i64,
    pub category: String,
    pub attributes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SpawnedItem {
    pub id: String,
    pub template_id: i64,
    pub latitude: f64,
    pub longitude: f64,
    pub geohash: String,
    pub spawned_at: String,
    pub expires_at: String,
    pub collected_by: Option<String>,
    pub collected_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearbyItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub sprite_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub distance_meters: f64,
    pub collectible: bool,
}
