//! Common types and utilities shared across the trading engine
//!
//! This crate provides the foundational types for:
//! - Asset classes (Stock, ETF, Crypto, Bond)
//! - Order types and structures
//! - Market data structures
//! - Money handling with decimal precision
//! - Common error types

pub mod errors;
pub mod types;
pub mod utils;

// Re-export commonly used types
pub use errors::TradingError;
pub use types::asset::{AssetClass, Currency, Exchange, Symbol};
pub use types::market::{Candle, OrderBookLevel, OrderBookSnapshot, Quote};
pub use types::money::Money;
pub use types::order::{Order, OrderId, OrderStatus, OrderType, Side, TimeInForce};
