use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

#[derive(Debug, Clone)]
pub struct PlayerConnection {
    pub player_id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub geohashes: Vec<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub connections: Arc<RwLock<HashMap<String, PlayerConnection>>>,
    pub item_events: broadcast::Sender<ItemEvent>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemEvent {
    Spawned {
        item_id: String,
        latitude: f64,
        longitude: f64,
        geohash: String,
    },
    Collected {
        item_id: String,
        by_player: String,
    },
    Expired {
        item_id: String,
    },
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        let (item_events, _) = broadcast::channel(1024);
        Self {
            db,
            connections: Arc::new(RwLock::new(HashMap::new())),
            item_events,
        }
    }
}
