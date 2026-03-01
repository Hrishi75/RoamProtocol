mod config;
mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;
mod state;

use axum::{
    middleware as axum_mw,
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();

    let pool = db::init_pool().await;
    db::run_migrations(&pool).await;

    let app_state = state::AppState::new(pool);

    // Start background spawn task
    let spawn_state = app_state.clone();
    tokio::spawn(async move {
        services::spawn_service::spawn_loop(spawn_state).await;
    });

    // Start background cleanup task (expired items)
    let cleanup_state = app_state.clone();
    tokio::spawn(async move {
        services::spawn_service::cleanup_loop(cleanup_state).await;
    });

    // Routes that require authentication
    let protected = Router::new()
        .route("/api/player/profile", get(handlers::player::get_profile))
        .route(
            "/api/player/position",
            post(handlers::player::update_position),
        )
        .route("/api/items/nearby", get(handlers::items::get_nearby))
        .route(
            "/api/items/collect/{item_id}",
            post(handlers::items::collect_item),
        )
        .route("/api/inventory", get(handlers::inventory::get_inventory))
        .layer(axum_mw::from_fn_with_state(
            app_state.clone(),
            middleware::auth::auth_middleware,
        ));

    // Public routes + WebSocket
    let app = Router::new()
        .route("/api/auth/register", post(handlers::auth::register))
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/ws", get(handlers::ws::ws_handler))
        .merge(protected)
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config::SERVER_PORT));
    tracing::info!("RoamProtocol server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
