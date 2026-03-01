use axum::{extract::State, Json};
use uuid::Uuid;

use crate::error::AppError;
use crate::models::player::{AuthResponse, RegisterRequest};
use crate::state::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let player_id = Uuid::new_v4().to_string();
    let token = Uuid::new_v4().to_string();

    sqlx::query("INSERT INTO players (id, username, token) VALUES ($1, $2, $3)")
        .bind(&player_id)
        .bind(&req.username)
        .bind(&token)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::BadRequest(format!("Username taken: {}", e)))?;

    Ok(Json(AuthResponse { player_id, token }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let player = sqlx::query_as::<_, (String, String)>(
        "SELECT id, token FROM players WHERE username = $1",
    )
    .bind(&req.username)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Player not found".into()))?;

    Ok(Json(AuthResponse {
        player_id: player.0,
        token: player.1,
    }))
}
