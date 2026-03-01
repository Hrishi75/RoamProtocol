use crate::config::*;
use crate::state::AppState;
use geohash::{decode, encode, neighbors, Coord};
use rand::Rng;
use std::collections::HashSet;
use tokio::time::{interval, Duration};
use uuid::Uuid;

const RARITY_WEIGHTS: &[(&str, u32)] = &[
    ("common", 50),
    ("uncommon", 25),
    ("rare", 15),
    ("epic", 8),
    ("legendary", 2),
];

pub async fn spawn_loop(state: AppState) {
    let mut ticker = interval(Duration::from_secs(SPAWN_INTERVAL_SECS));

    loop {
        ticker.tick().await;

        let connections = state.connections.read().await;
        if connections.is_empty() {
            continue;
        }

        // Collect unique geohash cells across all active players
        let mut cells_to_check: HashSet<String> = HashSet::new();
        for conn in connections.values() {
            if conn.latitude != 0.0 || conn.longitude != 0.0 {
                let cell = encode(
                    Coord {
                        x: conn.longitude,
                        y: conn.latitude,
                    },
                    GEOHASH_PRECISION,
                )
                .unwrap_or_default();

                cells_to_check.insert(cell.clone());
                if let Ok(nbrs) = neighbors(&cell) {
                    for n in [
                        nbrs.n, nbrs.ne, nbrs.e, nbrs.se, nbrs.s, nbrs.sw, nbrs.w, nbrs.nw,
                    ] {
                        cells_to_check.insert(n);
                    }
                }
            }
        }
        drop(connections);

        for cell in &cells_to_check {
            if let Err(e) = try_spawn_in_cell(&state, cell).await {
                tracing::warn!("Spawn error in cell {}: {}", cell, e);
            }
        }
    }
}

async fn try_spawn_in_cell(state: &AppState, geohash: &str) -> Result<(), sqlx::Error> {
    // Check current active item count in this cell
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM spawned_items
         WHERE geohash = ? AND collected_by IS NULL AND expires_at > datetime('now')",
    )
    .bind(geohash)
    .fetch_one(&state.db)
    .await?;

    if count.0 >= MAX_ITEMS_PER_CELL {
        return Ok(());
    }

    // Check spawn cooldown
    let cooldown: Option<(String,)> =
        sqlx::query_as("SELECT last_spawn_at FROM spawn_cooldowns WHERE geohash = ?")
            .bind(geohash)
            .fetch_optional(&state.db)
            .await?;

    if let Some((last_spawn,)) = cooldown {
        let elapsed: (i64,) = sqlx::query_as(
            "SELECT (strftime('%s','now') - strftime('%s', ?)) as elapsed",
        )
        .bind(&last_spawn)
        .fetch_one(&state.db)
        .await?;

        if elapsed.0 < SPAWN_COOLDOWN_SECS {
            return Ok(());
        }
    }

    // Pick rarity by weighted random (compute all random values before any .await)
    let (chosen_rarity, lat_jitter, lng_jitter) = {
        let mut rng = rand::thread_rng();
        let total_weight: u32 = RARITY_WEIGHTS.iter().map(|(_, w)| w).sum();
        let mut roll = rng.gen_range(0..total_weight);
        let mut chosen = "common";
        for (rarity, weight) in RARITY_WEIGHTS {
            if roll < *weight {
                chosen = rarity;
                break;
            }
            roll -= weight;
        }
        (
            chosen,
            rng.gen_range(-0.0005..0.0005_f64),
            rng.gen_range(-0.0005..0.0005_f64),
        )
    };

    // Pick a random template of that rarity
    let template: Option<(i64,)> = sqlx::query_as(
        "SELECT id FROM item_templates WHERE rarity = ? ORDER BY RANDOM() LIMIT 1",
    )
    .bind(chosen_rarity)
    .fetch_optional(&state.db)
    .await?;

    let template_id = match template {
        Some((id,)) => id,
        None => return Ok(()),
    };

    // Decode geohash center, add random jitter for exact position
    let (center, _, _) =
        decode(geohash).map_err(|_| sqlx::Error::Protocol("geohash decode failed".into()))?;
    let lat = center.y + lat_jitter;
    let lng = center.x + lng_jitter;

    let item_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO spawned_items (id, template_id, latitude, longitude, geohash, expires_at)
         VALUES (?, ?, ?, ?, ?, datetime('now', '+' || ? || ' minutes'))",
    )
    .bind(&item_id)
    .bind(template_id)
    .bind(lat)
    .bind(lng)
    .bind(geohash)
    .bind(ITEM_TTL_MINUTES)
    .execute(&state.db)
    .await?;

    // Update cooldown tracker
    sqlx::query(
        "INSERT INTO spawn_cooldowns (geohash, last_spawn_at, item_count)
         VALUES (?, datetime('now'), 1)
         ON CONFLICT(geohash) DO UPDATE SET last_spawn_at = datetime('now'), item_count = item_count + 1",
    )
    .bind(geohash)
    .execute(&state.db)
    .await?;

    // Broadcast spawn event to connected players
    let _ = state.item_events.send(crate::state::ItemEvent::Spawned {
        item_id,
        latitude: lat,
        longitude: lng,
        geohash: geohash.to_string(),
    });

    Ok(())
}

/// Cleanup loop: remove expired items periodically
pub async fn cleanup_loop(state: AppState) {
    let mut ticker = interval(Duration::from_secs(60));
    loop {
        ticker.tick().await;
        let _ = sqlx::query(
            "DELETE FROM spawned_items WHERE expires_at < datetime('now') AND collected_by IS NULL",
        )
        .execute(&state.db)
        .await;
    }
}
