//! Market data service that aggregates multiple providers

use std::sync::Arc;
use tokio::sync::RwLock;

use common::types::asset::{AssetClass, Symbol};
use common::types::market::{Candle, OrderBookSnapshot, Quote};

use crate::cache::MarketDataCache;
use crate::providers::binance::BinanceProvider;
use crate::providers::traits::{CandleRequest, MarketDataProvider, ProviderError, ProviderResult};
use crate::providers::yahoo::YahooFinanceProvider;

/// Unified market data service
pub struct MarketDataService {
    binance: Arc<BinanceProvider>,
    yahoo: Arc<YahooFinanceProvider>,
    cache: Arc<RwLock<MarketDataCache>>,
}

impl MarketDataService {
    pub fn new() -> Self {
        Self {
            binance: Arc::new(BinanceProvider::new()),
            yahoo: Arc::new(YahooFinanceProvider::new()),
            cache: Arc::new(RwLock::new(MarketDataCache::new())),
        }
    }

    /// Get the appropriate provider for a symbol
    fn get_provider(&self, symbol: &Symbol) -> Arc<dyn MarketDataProvider> {
        match symbol.asset_class {
            AssetClass::Cryptocurrency => self.binance.clone(),
            AssetClass::Stock | AssetClass::Etf => self.yahoo.clone(),
            _ => self.yahoo.clone(), // Default to Yahoo for unsupported
        }
    }

    /// Get a quote for a symbol
    pub async fn get_quote(&self, symbol: &Symbol) -> ProviderResult<Quote> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(quote) = cache.get_quote(&symbol.ticker) {
                return Ok(quote);
            }
        }

        // Fetch from provider
        let provider = self.get_provider(symbol);
        let quote = provider.get_quote(symbol).await?;

        // Cache the result
        {
            let mut cache = self.cache.write().await;
            cache.set_quote(&symbol.ticker, quote.clone());
        }

        Ok(quote)
    }

    /// Get order book for a symbol
    pub async fn get_orderbook(
        &self,
        symbol: &Symbol,
        depth: u32,
    ) -> ProviderResult<OrderBookSnapshot> {
        let provider = self.get_provider(symbol);
        provider.get_orderbook(symbol, depth).await
    }

    /// Get historical candles
    pub async fn get_candles(&self, request: CandleRequest) -> ProviderResult<Vec<Candle>> {
        let provider = self.get_provider(&request.symbol);
        provider.get_candles(request).await
    }

    /// Get quotes for multiple symbols
    pub async fn get_quotes(&self, symbols: &[Symbol]) -> Vec<ProviderResult<Quote>> {
        let mut results = Vec::with_capacity(symbols.len());

        for symbol in symbols {
            results.push(self.get_quote(symbol).await);
        }

        results
    }

    /// Start real-time WebSocket feeds for crypto
    pub async fn start_crypto_feed(&self, symbols: Vec<String>) -> ProviderResult<()> {
        self.binance.start_websocket(symbols).await
    }

    /// Get Binance quote receiver for real-time updates
    pub fn crypto_quote_receiver(&self) -> tokio::sync::broadcast::Receiver<Quote> {
        self.binance.quote_receiver()
    }
}

impl Default for MarketDataService {
    fn default() -> Self {
        Self::new()
    }
}
