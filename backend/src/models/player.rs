use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Player {
    pub id: String,
    pub username: String,
    pub token: String,
    pub latitude: f64,
    pub longitude: f64,
    pub last_seen: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub player_id: String,
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct PositionUpdate {
    pub latitude: f64,
    pub longitude: f64,
}
