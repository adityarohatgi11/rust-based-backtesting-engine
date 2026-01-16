//! Trading tools that the LLM agent can use

pub mod market;
pub mod orders;
pub mod portfolio;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tool result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub data: Value,
    pub error: Option<String>,
}

impl ToolResult {
    pub fn success(data: Value) -> Self {
        Self {
            success: true,
            data,
            error: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: Value::Null,
            error: Some(message.into()),
        }
    }
}

/// All available tools for the trading agent
#[derive(Debug, Clone)]
pub enum TradingTool {
    GetQuote,
    GetPortfolio,
    GetPositions,
    GetOrderHistory,
    PlaceOrder,
    CancelOrder,
    GetMarketNews,
    AnalyzeStock,
}

impl TradingTool {
    /// Get all tools
    pub fn all() -> Vec<Self> {
        vec![
            Self::GetQuote,
            Self::GetPortfolio,
            Self::GetPositions,
            Self::GetOrderHistory,
            Self::PlaceOrder,
            Self::CancelOrder,
            Self::GetMarketNews,
            Self::AnalyzeStock,
        ]
    }

    /// Get tool name
    pub fn name(&self) -> &str {
        match self {
            Self::GetQuote => "get_quote",
            Self::GetPortfolio => "get_portfolio",
            Self::GetPositions => "get_positions",
            Self::GetOrderHistory => "get_order_history",
            Self::PlaceOrder => "place_order",
            Self::CancelOrder => "cancel_order",
            Self::GetMarketNews => "get_market_news",
            Self::AnalyzeStock => "analyze_stock",
        }
    }

    /// Get tool description
    pub fn description(&self) -> &str {
        match self {
            Self::GetQuote => "Get current price quote for a stock or cryptocurrency symbol",
            Self::GetPortfolio => "Get the user's portfolio summary including total value and P&L",
            Self::GetPositions => "Get all current positions the user holds",
            Self::GetOrderHistory => "Get the user's recent order history",
            Self::PlaceOrder => "Place a new buy or sell order (requires user confirmation)",
            Self::CancelOrder => "Cancel an existing open order",
            Self::GetMarketNews => "Get recent market news for a symbol",
            Self::AnalyzeStock => "Get technical analysis for a stock symbol",
        }
    }

    /// Get tool parameters schema
    pub fn parameters(&self) -> Value {
        match self {
            Self::GetQuote => serde_json::json!({
                "type": "object",
                "properties": {
                    "symbol": {
                        "type": "string",
                        "description": "The stock or crypto symbol (e.g., AAPL, BTC)"
                    }
                },
                "required": ["symbol"]
            }),
            Self::GetPortfolio => serde_json::json!({
                "type": "object",
                "properties": {}
            }),
            Self::GetPositions => serde_json::json!({
                "type": "object",
                "properties": {}
            }),
            Self::GetOrderHistory => serde_json::json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "description": "Number of orders to return (default 10)"
                    }
                }
            }),
            Self::PlaceOrder => serde_json::json!({
                "type": "object",
                "properties": {
                    "symbol": {
                        "type": "string",
                        "description": "The stock or crypto symbol"
                    },
                    "side": {
                        "type": "string",
                        "enum": ["buy", "sell"],
                        "description": "Whether to buy or sell"
                    },
                    "quantity": {
                        "type": "number",
                        "description": "Amount to buy or sell"
                    },
                    "order_type": {
                        "type": "string",
                        "enum": ["market", "limit"],
                        "description": "Type of order"
                    },
                    "limit_price": {
                        "type": "number",
                        "description": "Limit price (required for limit orders)"
                    }
                },
                "required": ["symbol", "side", "quantity"]
            }),
            Self::CancelOrder => serde_json::json!({
                "type": "object",
                "properties": {
                    "order_id": {
                        "type": "string",
                        "description": "The order ID to cancel"
                    }
                },
                "required": ["order_id"]
            }),
            Self::GetMarketNews => serde_json::json!({
                "type": "object",
                "properties": {
                    "symbol": {
                        "type": "string",
                        "description": "Symbol to get news for (optional)"
                    }
                }
            }),
            Self::AnalyzeStock => serde_json::json!({
                "type": "object",
                "properties": {
                    "symbol": {
                        "type": "string",
                        "description": "The stock symbol to analyze"
                    }
                },
                "required": ["symbol"]
            }),
        }
    }
}
