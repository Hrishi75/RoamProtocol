use crate::error::AppError;
use crate::models::player::Player;
use crate::services::geohash_utils;
use crate::state::AppState;
use uuid::Uuid;

pub async fn collect(
    state: &AppState,
    player: &Player,
    item_id: &str,
    max_distance: f64,
) -> Result<axum::Json<serde_json::Value>, AppError> {
    // 1. Get the spawned item (must be uncollected and not expired)
    let item = sqlx::query_as::<_, (String, f64, f64, i64)>(
        "SELECT id, latitude, longitude, template_id FROM spawned_items
         WHERE id = ? AND collected_by IS NULL AND expires_at > datetime('now')",
    )
    .bind(item_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound(
        "Item not found or already collected".into(),
    ))?;

    // 2. Server-side proximity check (anti-cheat)
    let distance = geohash_utils::haversine_meters(player.latitude, player.longitude, item.1, item.2);

    if distance > max_distance {
        return Err(AppError::TooFar(format!(
            "Too far to collect ({:.0}m away, need to be within {:.0}m)",
            distance, max_distance
        )));
    }

    // 3. Atomic collection (prevents double-collect race condition)
    let result = sqlx::query(
        "UPDATE spawned_items
         SET collected_by = ?, collected_at = datetime('now')
         WHERE id = ? AND collected_by IS NULL",
    )
    .bind(&player.id)
    .bind(item_id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Item was collected by another player".into(),
        ));
    }

    // 4. Add to inventory
    let inv_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO inventory (id, player_id, template_id, spawned_item_id, latitude, longitude)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&inv_id)
    .bind(&player.id)
    .bind(item.3)
    .bind(item_id)
    .bind(item.1)
    .bind(item.2)
    .execute(&state.db)
    .await?;

    // 5. Broadcast collection event
    let _ = state.item_events.send(crate::state::ItemEvent::Collected {
        item_id: item_id.to_string(),
        by_player: player.id.clone(),
    });

    // 6. Return collected item details
    let template = sqlx::query_as::<_, (String, String, String, String, i64, String)>(
        "SELECT name, description, rarity, sprite_name, base_value, attributes
         FROM item_templates WHERE id = ?",
    )
    .bind(item.3)
    .fetch_one(&state.db)
    .await?;

    Ok(axum::Json(serde_json::json!({
        "success": true,
        "item": {
            "id": inv_id,
            "name": template.0,
            "description": template.1,
            "rarity": template.2,
            "sprite_name": template.3,
            "base_value": template.4,
            "attributes": serde_json::from_str::<serde_json::Value>(&template.5).unwrap_or_default(),
            "collected_at": chrono::Utc::now().to_rfc3339(),
            "collected_latitude": item.1,
            "collected_longitude": item.2,
        },
        "message": format!("You collected {}!", template.0),
    })))
}
