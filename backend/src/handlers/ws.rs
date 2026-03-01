use axum::{
    extract::{
        ws::{Message, WebSocket},
        Query, State, WebSocketUpgrade,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;

use crate::services::geohash_utils;
use crate::state::{AppState, PlayerConnection};

#[derive(Deserialize)]
pub struct WsParams {
    token: String,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<WsParams>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    // Authenticate via query param (browsers can't set headers on WS handshake)
    let player = sqlx::query_as::<_, crate::models::player::Player>(
        "SELECT * FROM players WHERE token = ?",
    )
    .bind(&params.token)
    .fetch_optional(&state.db)
    .await;

    match player {
        Ok(Some(player)) => {
            ws.on_upgrade(move |socket| handle_socket(socket, player.id, state))
        }
        _ => ws.on_upgrade(|mut socket| async move {
            let _ = socket.send(Message::Close(None)).await;
        }),
    }
}

async fn handle_socket(socket: WebSocket, player_id: String, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    // Subscribe to item events broadcast
    let mut item_rx = state.item_events.subscribe();

    // Register this connection
    {
        let mut conns = state.connections.write().await;
        conns.insert(
            player_id.clone(),
            PlayerConnection {
                player_id: player_id.clone(),
                latitude: 0.0,
                longitude: 0.0,
                geohashes: vec![],
            },
        );
    }

    let pid_send = player_id.clone();
    let state_send = state.clone();

    // Task: forward relevant item events to this client
    let mut send_task = tokio::spawn(async move {
        while let Ok(event) = item_rx.recv().await {
            let conns = state_send.connections.read().await;
            if let Some(conn) = conns.get(&pid_send) {
                let relevant = match &event {
                    crate::state::ItemEvent::Spawned { geohash, .. } => conn
                        .geohashes
                        .iter()
                        .any(|g| geohash.starts_with(g) || g.starts_with(geohash)),
                    _ => true,
                };
                if relevant {
                    let msg = serde_json::to_string(&event).unwrap();
                    if sender.send(Message::Text(msg.into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    // Task: receive position updates from client
    let pid_recv = player_id.clone();
    let state_recv = state.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                if let Ok(client_msg) = serde_json::from_str::<serde_json::Value>(&text) {
                    if client_msg["type"] == "position_update" {
                        let lat = client_msg["latitude"].as_f64().unwrap_or(0.0);
                        let lng = client_msg["longitude"].as_f64().unwrap_or(0.0);

                        // Update in-memory connection state
                        let geohashes = geohash_utils::get_cell_and_neighbors(lat, lng, 7);
                        {
                            let mut conns = state_recv.connections.write().await;
                            if let Some(conn) = conns.get_mut(&pid_recv) {
                                conn.latitude = lat;
                                conn.longitude = lng;
                                conn.geohashes = geohashes;
                            }
                        }

                        // Persist position to DB
                        let _ = sqlx::query(
                            "UPDATE players SET latitude = ?, longitude = ?, last_seen = datetime('now') WHERE id = ?",
                        )
                        .bind(lat)
                        .bind(lng)
                        .bind(&pid_recv)
                        .execute(&state_recv.db)
                        .await;
                    }
                }
            }
        }
    });

    // Wait for either task to finish, then abort the other
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    // Cleanup: remove connection
    {
        let mut conns = state.connections.write().await;
        conns.remove(&player_id);
    }
}
