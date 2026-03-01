use axum::{
    extract::{Extension, Path, State},
    Json,
};

use crate::config::*;
use crate::error::AppError;
use crate::models::item::NearbyItem;
use crate::models::player::Player;
use crate::services::{collection_service, geohash_utils};
use crate::state::AppState;

pub async fn get_nearby(
    Extension(player): Extension<Player>,
    State(state): State<AppState>,
) -> Result<Json<Vec<NearbyItem>>, AppError> {
    let geohashes =
        geohash_utils::get_cell_and_neighbors(player.latitude, player.longitude, GEOHASH_PRECISION);

    // Build query with geohash IN clause using PostgreSQL $N placeholders
    let placeholders: Vec<String> = geohashes
        .iter()
        .enumerate()
        .map(|(i, _)| format!("${}", i + 1))
        .collect();
    let query = format!(
        "SELECT s.id, s.latitude, s.longitude, t.name, t.description, t.rarity, t.sprite_name
         FROM spawned_items s
         JOIN item_templates t ON s.template_id = t.id
         WHERE s.collected_by IS NULL
           AND s.expires_at > NOW()
           AND s.geohash IN ({})
         ORDER BY s.spawned_at DESC
         LIMIT 50",
        placeholders.join(",")
    );

    let mut q = sqlx::query_as::<_, (String, f64, f64, String, String, String, String)>(&query);
    for gh in &geohashes {
        q = q.bind(gh);
    }

    let rows = q.fetch_all(&state.db).await?;

    let items: Vec<NearbyItem> = rows
        .into_iter()
        .filter_map(|(id, lat, lng, name, desc, rarity, sprite)| {
            let dist =
                geohash_utils::haversine_meters(player.latitude, player.longitude, lat, lng);
            if dist <= VISIBILITY_RADIUS_M {
                Some(NearbyItem {
                    id,
                    name,
                    description: desc,
                    rarity,
                    sprite_name: sprite,
                    latitude: lat,
                    longitude: lng,
                    distance_meters: dist,
                    collectible: dist <= COLLECTION_RADIUS_M,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(Json(items))
}

pub async fn collect_item(
    Extension(player): Extension<Player>,
    State(state): State<AppState>,
    Path(item_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    collection_service::collect(&state, &player, &item_id, COLLECTION_RADIUS_M).await
}
