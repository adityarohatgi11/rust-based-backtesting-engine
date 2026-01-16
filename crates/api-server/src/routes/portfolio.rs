//! Portfolio routes

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

use persistence::repositories::position::{PositionEntity, PositionRepository};
use persistence::repositories::trade::{TradeEntity, TradeRepository};

use crate::{extractors::AuthUser, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_portfolio))
        .route("/positions", get(list_positions))
        .route("/trades", get(list_trades))
        .route("/summary", get(get_summary))
}

/// Position response
#[derive(Debug, Serialize)]
pub struct PositionResponse {
    pub id: Uuid,
    pub symbol: String,
    pub quantity: String,
    pub average_cost: String,
    pub current_value: Option<String>,
    pub unrealized_pnl: Option<String>,
    pub unrealized_pnl_percent: Option<String>,
}

impl From<PositionEntity> for PositionResponse {
    fn from(pos: PositionEntity) -> Self {
        Self {
            id: pos.id,
            symbol: pos.symbol,
            quantity: pos.quantity.to_string(),
            average_cost: pos.average_cost.to_string(),
            current_value: None,          // Would need market data
            unrealized_pnl: None,         // Would need market data
            unrealized_pnl_percent: None, // Would need market data
        }
    }
}

/// Trade response
#[derive(Debug, Serialize)]
pub struct TradeResponse {
    pub id: Uuid,
    pub symbol: String,
    pub side: String,
    pub price: String,
    pub quantity: String,
    pub value: String,
    pub executed_at: String,
}

/// Portfolio summary
#[derive(Debug, Serialize)]
pub struct PortfolioSummary {
    pub total_value: String,
    pub cash_balance: String,
    pub positions_value: String,
    pub total_pnl: String,
    pub total_pnl_percent: String,
    pub day_pnl: String,
    pub day_pnl_percent: String,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// Get portfolio overview
async fn get_portfolio(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<PositionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let position_repo = PositionRepository::new(state.db_pool.clone());

    let positions = position_repo
        .find_by_user_id(user.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    // In a real implementation, we'd fetch current prices and calculate P&L
    let responses: Vec<PositionResponse> =
        positions.into_iter().map(PositionResponse::from).collect();

    Ok(Json(responses))
}

/// List all positions
async fn list_positions(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<PositionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    get_portfolio(State(state), user).await
}

/// List trade history
async fn list_trades(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<TradeResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let trade_repo = TradeRepository::new(state.db_pool.clone());

    let trades = trade_repo
        .find_by_user_id(user.user_id, 100, 0)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    // We'd need order info to determine buy/sell side
    let responses: Vec<TradeResponse> = trades
        .into_iter()
        .map(|t| TradeResponse {
            id: t.id,
            symbol: t.symbol,
            side: "UNKNOWN".to_string(), // Would need to join with orders
            price: t.price.to_string(),
            quantity: t.quantity.to_string(),
            value: (t.price * t.quantity).to_string(),
            executed_at: t.executed_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(responses))
}

/// Get portfolio summary
async fn get_summary(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<PortfolioSummary>, (StatusCode, Json<ErrorResponse>)> {
    let position_repo = PositionRepository::new(state.db_pool.clone());

    let positions = position_repo
        .find_by_user_id(user.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    // Calculate total cost basis (would need market data for actual values)
    let total_cost_basis: Decimal = positions.iter().map(|p| p.quantity * p.average_cost).sum();

    // In a real implementation:
    // - Fetch account balance from account_balances table
    // - Fetch current prices from market data service
    // - Calculate real P&L

    Ok(Json(PortfolioSummary {
        total_value: "100000.00".to_string(), // Placeholder
        cash_balance: "50000.00".to_string(), // Placeholder
        positions_value: total_cost_basis.to_string(),
        total_pnl: "5000.00".to_string(),      // Placeholder
        total_pnl_percent: "5.00".to_string(), // Placeholder
        day_pnl: "500.00".to_string(),         // Placeholder
        day_pnl_percent: "0.50".to_string(),   // Placeholder
    }))
}
