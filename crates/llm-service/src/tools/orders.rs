//! Order tools

use super::ToolResult;
use uuid::Uuid;

/// Order request for placing orders
#[derive(Debug)]
pub struct OrderRequest {
    pub symbol: String,
    pub side: String,
    pub quantity: f64,
    pub order_type: Option<String>,
    pub limit_price: Option<f64>,
}

/// Place a new order
/// Note: In production, this would require user confirmation
pub async fn place_order(request: OrderRequest) -> ToolResult {
    // Generate a mock order ID
    let order_id = format!("ord_{}", Uuid::new_v4().simple());

    ToolResult::success(serde_json::json!({
        "order_id": order_id,
        "symbol": request.symbol.to_uppercase(),
        "side": request.side.to_uppercase(),
        "quantity": request.quantity,
        "order_type": request.order_type.unwrap_or("MARKET".to_string()),
        "limit_price": request.limit_price,
        "status": "PENDING_CONFIRMATION",
        "message": format!(
            "Order to {} {} {} at {} requires your confirmation.",
            request.side.to_uppercase(),
            request.quantity,
            request.symbol.to_uppercase(),
            request.limit_price.map(|p| format!("${:.2}", p)).unwrap_or("market price".to_string())
        ),
        "requires_confirmation": true
    }))
}

/// Cancel an order
pub async fn cancel_order(order_id: &str) -> ToolResult {
    ToolResult::success(serde_json::json!({
        "order_id": order_id,
        "status": "CANCELLED",
        "message": format!("Order {} has been cancelled.", order_id)
    }))
}
