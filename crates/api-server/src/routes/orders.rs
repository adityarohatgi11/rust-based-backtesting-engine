//! Order management routes

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use persistence::repositories::order::{CreateOrder, OrderEntity, OrderRepository};

use crate::{extractors::AuthUser, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_orders))
        .route("/", post(create_order))
        .route("/:id", get(get_order))
        .route("/:id", delete(cancel_order))
        .route("/open", get(list_open_orders))
}

/// Query parameters for listing orders
#[derive(Debug, Deserialize)]
pub struct ListOrdersQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Create order request
#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub symbol: String,
    pub side: String,       // "BUY" or "SELL"
    pub order_type: String, // "MARKET", "LIMIT", "STOP", "STOP_LIMIT"
    pub quantity: Decimal,
    pub limit_price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    #[serde(default = "default_time_in_force")]
    pub time_in_force: String,
}

fn default_time_in_force() -> String {
    "GTC".to_string()
}

/// Order response
#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: Uuid,
    pub symbol: String,
    pub side: String,
    pub order_type: String,
    pub quantity: String,
    pub limit_price: Option<String>,
    pub stop_price: Option<String>,
    pub filled_quantity: String,
    pub average_fill_price: Option<String>,
    pub status: String,
    pub time_in_force: String,
    pub created_at: String,
}

impl From<OrderEntity> for OrderResponse {
    fn from(order: OrderEntity) -> Self {
        Self {
            id: order.id,
            symbol: order.symbol,
            side: order.side,
            order_type: order.order_type,
            quantity: order.quantity.to_string(),
            limit_price: order.limit_price.map(|p| p.to_string()),
            stop_price: order.stop_price.map(|p| p.to_string()),
            filled_quantity: order.filled_quantity.to_string(),
            average_fill_price: order.average_fill_price.map(|p| p.to_string()),
            status: order.status,
            time_in_force: order.time_in_force,
            created_at: order.created_at.to_rfc3339(),
        }
    }
}

/// List response
#[derive(Debug, Serialize)]
pub struct ListOrdersResponse {
    pub orders: Vec<OrderResponse>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// List user's orders
async fn list_orders(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListOrdersQuery>,
) -> Result<Json<ListOrdersResponse>, (StatusCode, Json<ErrorResponse>)> {
    let limit = query.limit.unwrap_or(50).min(100);
    let offset = query.offset.unwrap_or(0);

    let order_repo = OrderRepository::new(state.db_pool.clone());

    let orders = order_repo
        .find_by_user_id(user.user_id, limit, offset)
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

    let total = order_repo.count_by_user_id(user.user_id).await.unwrap_or(0);

    Ok(Json(ListOrdersResponse {
        orders: orders.into_iter().map(OrderResponse::from).collect(),
        total,
        limit,
        offset,
    }))
}

/// Create a new order
async fn create_order(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, Json<ErrorResponse>)> {
    // Validate input
    if req.quantity <= Decimal::ZERO {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "INVALID_QUANTITY".to_string(),
                message: "Quantity must be positive".to_string(),
            }),
        ));
    }

    // Validate order type requires limit price
    if req.order_type == "LIMIT" || req.order_type == "STOP_LIMIT" {
        if req.limit_price.is_none() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "MISSING_LIMIT_PRICE".to_string(),
                    message: "Limit price required for limit orders".to_string(),
                }),
            ));
        }
    }

    // Validate stop orders require stop price
    if req.order_type == "STOP" || req.order_type == "STOP_LIMIT" {
        if req.stop_price.is_none() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "MISSING_STOP_PRICE".to_string(),
                    message: "Stop price required for stop orders".to_string(),
                }),
            ));
        }
    }

    let order_repo = OrderRepository::new(state.db_pool.clone());

    let order = order_repo
        .create(CreateOrder {
            user_id: user.user_id,
            symbol: req.symbol.to_uppercase(),
            side: req.side.to_uppercase(),
            order_type: req.order_type.to_uppercase(),
            quantity: req.quantity,
            limit_price: req.limit_price,
            stop_price: req.stop_price,
            time_in_force: req.time_in_force.to_uppercase(),
        })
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

    // TODO: Submit order to matching engine
    // state.matching_engine.submit_order(order.clone()).await;

    Ok((StatusCode::CREATED, Json(OrderResponse::from(order))))
}

/// Get a specific order
async fn get_order(
    State(state): State<AppState>,
    user: AuthUser,
    Path(order_id): Path<Uuid>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<ErrorResponse>)> {
    let order_repo = OrderRepository::new(state.db_pool.clone());

    let order = order_repo
        .find_by_id(order_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "ORDER_NOT_FOUND".to_string(),
                    message: "Order not found".to_string(),
                }),
            )
        })?;

    // Verify ownership
    if order.user_id != user.user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "FORBIDDEN".to_string(),
                message: "You don't have access to this order".to_string(),
            }),
        ));
    }

    Ok(Json(OrderResponse::from(order)))
}

/// Cancel an order
async fn cancel_order(
    State(state): State<AppState>,
    user: AuthUser,
    Path(order_id): Path<Uuid>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<ErrorResponse>)> {
    let order_repo = OrderRepository::new(state.db_pool.clone());

    let order = order_repo
        .cancel(order_id, user.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "ORDER_NOT_FOUND".to_string(),
                    message: "Order not found or already completed".to_string(),
                }),
            )
        })?;

    // TODO: Remove from matching engine
    // state.matching_engine.cancel_order(&order.symbol, order_id).await;

    Ok(Json(OrderResponse::from(order)))
}

/// List open orders
async fn list_open_orders(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<OrderResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let order_repo = OrderRepository::new(state.db_pool.clone());

    let orders = order_repo
        .find_open_by_user_id(user.user_id)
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

    Ok(Json(orders.into_iter().map(OrderResponse::from).collect()))
}
