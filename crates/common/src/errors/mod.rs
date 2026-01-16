//! Error types for the trading engine

use thiserror::Error;

/// Main error type for trading operations
#[derive(Error, Debug)]
pub enum TradingError {
    #[error("Order not found: {0}")]
    OrderNotFound(String),

    #[error("Insufficient funds: required {required}, available {available}")]
    InsufficientFunds { required: String, available: String },

    #[error("Insufficient position: required {required}, available {available}")]
    InsufficientPosition { required: String, available: String },

    #[error("Invalid order: {0}")]
    InvalidOrder(String),

    #[error("Invalid symbol: {0}")]
    InvalidSymbol(String),

    #[error("Market closed")]
    MarketClosed,

    #[error("Order already filled or cancelled")]
    OrderNotActive,

    #[error("Price out of range: {0}")]
    PriceOutOfRange(String),

    #[error("Quantity must be positive")]
    InvalidQuantity,

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Authorization failed: {0}")]
    AuthorizationFailed(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("External API error: {0}")]
    ExternalApiError(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl TradingError {
    /// Get the error code for API responses
    pub fn error_code(&self) -> &'static str {
        match self {
            TradingError::OrderNotFound(_) => "ORDER_NOT_FOUND",
            TradingError::InsufficientFunds { .. } => "INSUFFICIENT_FUNDS",
            TradingError::InsufficientPosition { .. } => "INSUFFICIENT_POSITION",
            TradingError::InvalidOrder(_) => "INVALID_ORDER",
            TradingError::InvalidSymbol(_) => "INVALID_SYMBOL",
            TradingError::MarketClosed => "MARKET_CLOSED",
            TradingError::OrderNotActive => "ORDER_NOT_ACTIVE",
            TradingError::PriceOutOfRange(_) => "PRICE_OUT_OF_RANGE",
            TradingError::InvalidQuantity => "INVALID_QUANTITY",
            TradingError::RateLimitExceeded => "RATE_LIMIT_EXCEEDED",
            TradingError::AuthenticationFailed(_) => "AUTHENTICATION_FAILED",
            TradingError::AuthorizationFailed(_) => "AUTHORIZATION_FAILED",
            TradingError::DatabaseError(_) => "DATABASE_ERROR",
            TradingError::ExternalApiError(_) => "EXTERNAL_API_ERROR",
            TradingError::InternalError(_) => "INTERNAL_ERROR",
        }
    }

    /// Get HTTP status code for this error
    pub fn status_code(&self) -> u16 {
        match self {
            TradingError::OrderNotFound(_) => 404,
            TradingError::InsufficientFunds { .. } => 400,
            TradingError::InsufficientPosition { .. } => 400,
            TradingError::InvalidOrder(_) => 400,
            TradingError::InvalidSymbol(_) => 400,
            TradingError::MarketClosed => 400,
            TradingError::OrderNotActive => 400,
            TradingError::PriceOutOfRange(_) => 400,
            TradingError::InvalidQuantity => 400,
            TradingError::RateLimitExceeded => 429,
            TradingError::AuthenticationFailed(_) => 401,
            TradingError::AuthorizationFailed(_) => 403,
            TradingError::DatabaseError(_) => 500,
            TradingError::ExternalApiError(_) => 502,
            TradingError::InternalError(_) => 500,
        }
    }
}
