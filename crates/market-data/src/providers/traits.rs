//! Market data provider trait

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use common::types::asset::{AssetClass, Symbol};
use common::types::market::{Candle, CandleInterval, OrderBookSnapshot, Quote};

/// Request for historical candle data
pub struct CandleRequest {
    pub symbol: Symbol,
    pub interval: CandleInterval,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub limit: Option<u32>,
}

/// Result type for provider operations
pub type ProviderResult<T> = Result<T, ProviderError>;

/// Errors that can occur in market data providers
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("Symbol not found: {0}")]
    SymbolNotFound(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Invalid response: {0}")]
    InvalidResponse(String),

    #[error("Not supported: {0}")]
    NotSupported(String),
}

/// Trait for market data providers
#[async_trait]
pub trait MarketDataProvider: Send + Sync {
    /// Get the name of this provider
    fn name(&self) -> &str;

    /// Get supported asset types
    fn supported_assets(&self) -> Vec<AssetClass>;

    /// Get a quote for a symbol
    async fn get_quote(&self, symbol: &Symbol) -> ProviderResult<Quote>;

    /// Get order book snapshot
    async fn get_orderbook(&self, symbol: &Symbol, depth: u32)
        -> ProviderResult<OrderBookSnapshot>;

    /// Get historical candles
    async fn get_candles(&self, request: CandleRequest) -> ProviderResult<Vec<Candle>>;

    /// Check if a symbol is supported
    async fn is_symbol_supported(&self, symbol: &Symbol) -> bool {
        self.supported_assets().contains(&symbol.asset_class)
    }
}
