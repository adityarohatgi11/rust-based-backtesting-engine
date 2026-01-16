//! API routes

use axum::{
    routing::{delete, get, post},
    Router,
};

pub mod auth;
pub mod health;
pub mod orders;
pub mod portfolio;

use crate::AppState;

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .nest("/auth", auth::routes())
        .nest("/orders", orders::routes())
        .nest("/portfolio", portfolio::routes())
}
