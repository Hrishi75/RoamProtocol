use axum::{extract::State, Extension, Json};

use crate::error::AppError;
use crate::models::inventory::InventoryItem;
use crate::models::player::Player;
use crate::state::AppState;

pub async fn get_inventory(
    Extension(player): Extension<Player>,
    State(state): State<AppState>,
) -> Result<Json<Vec<InventoryItem>>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, i64, String, String, f64, f64)>(
        "SELECT i.id, t.name, t.description, t.rarity, t.sprite_name, t.base_value, t.attributes::TEXT,
                i.collected_at::TEXT, i.latitude, i.longitude
         FROM inventory i
         JOIN item_templates t ON i.template_id = t.id
         WHERE i.player_id = $1
         ORDER BY i.collected_at DESC",
    )
    .bind(&player.id)
    .fetch_all(&state.db)
    .await?;

    let items: Vec<InventoryItem> = rows
        .into_iter()
        .map(|(id, name, desc, rarity, sprite, value, attrs, collected_at, lat, lng)| {
            InventoryItem {
                id,
                name,
                description: desc,
                rarity,
                sprite_name: sprite,
                base_value: value,
                attributes: serde_json::from_str(&attrs).unwrap_or_default(),
                collected_at,
                collected_latitude: lat,
                collected_longitude: lng,
            }
        })
        .collect();

    Ok(Json(items))
}
