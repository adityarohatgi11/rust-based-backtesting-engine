//! Trading Engine API Server
//!
//! Main entry point for the HTTP/WebSocket API server.

use axum::{routing::get, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::mpsc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod extractors;
mod routes;
mod websocket;

use auth::{JwtConfig, JwtService};
use core_engine::MatchingEngine;
use persistence::postgres::pool::{create_pool_from_env, DbPool};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db_pool: DbPool,
    pub jwt_service: JwtService,
    pub matching_engine: Arc<MatchingEngine>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,trading_engine=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load environment variables
    dotenvy::dotenv().ok();

    tracing::info!("🚀 Starting Trading Engine API Server");

    // Initialize database pool
    let db_pool = create_pool_from_env()
        .await
        .expect("Failed to create database pool");
    tracing::info!("✅ Database connection established");

    // Run migrations
    if let Err(e) = persistence::postgres::migrations::run_migrations(&db_pool).await {
        tracing::error!("Failed to run migrations: {}", e);
    } else {
        tracing::info!("✅ Database migrations complete");
    }

    // Initialize JWT service
    let jwt_config = JwtConfig::from_env();
    let jwt_service = JwtService::new(jwt_config);
    tracing::info!("✅ JWT service initialized");

    // Initialize matching engine
    let (event_tx, mut event_rx) = mpsc::channel(10000);
    let matching_engine = Arc::new(MatchingEngine::new(event_tx));
    tracing::info!("✅ Matching engine initialized");

    // Spawn event processor
    let engine_clone = matching_engine.clone();
    tokio::spawn(async move {
        while let Some(event) = event_rx.recv().await {
            tracing::debug!("Match event: {:?}", event);
            // TODO: Broadcast to WebSocket clients
        }
    });

    // Create app state
    let state = AppState {
        db_pool,
        jwt_service,
        matching_engine,
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the router
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/ws", get(websocket::ws_handler))
        .nest("/api/v1", routes::api_routes())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // Run the server
    let port: u16 = std::env::var("SERVER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("📡 Listening on http://{}", addr);
    tracing::info!("📖 API docs: http://{}/api/v1/health", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    r#"
    Rust Trading Engine API v0.1.0
    
    Endpoints:
    - GET  /health           - Health check
    - POST /api/v1/auth/register   - Register user
    - POST /api/v1/auth/login      - Login
    - POST /api/v1/auth/refresh    - Refresh token
    - GET  /api/v1/orders          - List orders
    - POST /api/v1/orders          - Create order
    - GET  /api/v1/orders/:id      - Get order
    - DELETE /api/v1/orders/:id    - Cancel order
    - GET  /api/v1/portfolio       - Get portfolio
    - GET  /api/v1/portfolio/trades - Trade history
    - WS   /ws                      - WebSocket connection
    "#
}

async fn health_check() -> &'static str {
    "OK"
}
