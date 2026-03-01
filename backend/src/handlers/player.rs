use axum::{extract::State, Extension, Json};

use crate::error::AppError;
use crate::models::player::{Player, PositionUpdate};
use crate::state::AppState;

pub async fn get_profile(
    Extension(player): Extension<Player>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "id": player.id,
        "username": player.username,
        "latitude": player.latitude,
        "longitude": player.longitude,
        "last_seen": player.last_seen,
        "created_at": player.created_at,
    }))
}

pub async fn update_position(
    Extension(player): Extension<Player>,
    State(state): State<AppState>,
    Json(pos): Json<PositionUpdate>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query(
        "UPDATE players SET latitude = $1, longitude = $2, last_seen = NOW() WHERE id = $3",
    )
    .bind(pos.latitude)
    .bind(pos.longitude)
    .bind(&player.id)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}
