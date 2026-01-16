//! Binance market data provider
//!
//! Free real-time cryptocurrency data via WebSocket and REST API.
//! Docs: https://binance-docs.github.io/apidocs/

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio_tungstenite::{connect_async, tungstenite::Message};

use common::types::asset::{AssetClass, Currency, Exchange, Symbol};
use common::types::market::{Candle, CandleInterval, OrderBookLevel, OrderBookSnapshot, Quote};

use super::traits::{CandleRequest, MarketDataProvider, ProviderError, ProviderResult};

const BINANCE_REST_URL: &str = "https://api.binance.com";
const BINANCE_WS_URL: &str = "wss://stream.binance.com:9443/ws";

/// Binance market data provider
pub struct BinanceProvider {
    client: reqwest::Client,
    quote_tx: broadcast::Sender<Quote>,
    subscriptions: Arc<RwLock<HashMap<String, bool>>>,
}

impl BinanceProvider {
    pub fn new() -> Self {
        let (quote_tx, _) = broadcast::channel(10000);
        Self {
            client: reqwest::Client::new(),
            quote_tx,
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get quote sender for external subscription
    pub fn quote_receiver(&self) -> broadcast::Receiver<Quote> {
        self.quote_tx.subscribe()
    }

    /// Convert symbol to Binance format (e.g., "BTC" -> "BTCUSDT")
    fn to_binance_symbol(symbol: &Symbol) -> String {
        format!("{}USDT", symbol.ticker.to_uppercase())
    }

    /// Convert Binance symbol back to our format
    fn from_binance_symbol(binance_symbol: &str) -> Symbol {
        let ticker = binance_symbol.replace("USDT", "");
        Symbol::crypto(&ticker)
    }

    /// Start WebSocket connection for real-time quotes
    pub async fn start_websocket(&self, symbols: Vec<String>) -> ProviderResult<()> {
        if symbols.is_empty() {
            return Ok(());
        }

        // Build stream names
        let streams: Vec<String> = symbols
            .iter()
            .map(|s| format!("{}@ticker", s.to_lowercase()))
            .collect();

        let url = format!(
            "{}/stream?streams={}",
            BINANCE_WS_URL.replace("/ws", ""),
            streams.join("/")
        );

        tracing::info!("Connecting to Binance WebSocket: {}", url);

        let (ws_stream, _) = connect_async(&url)
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        let (mut write, mut read) = ws_stream.split();
        let quote_tx = self.quote_tx.clone();

        // Spawn WebSocket handler
        tokio::spawn(async move {
            while let Some(msg) = read.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(wrapper) = serde_json::from_str::<BinanceStreamWrapper>(&text) {
                            if let Ok(ticker) =
                                serde_json::from_value::<BinanceTicker>(wrapper.data)
                            {
                                let quote = Quote {
                                    symbol: Self::from_binance_symbol(&ticker.symbol),
                                    bid: Decimal::from_str(&ticker.best_bid).unwrap_or_default(),
                                    ask: Decimal::from_str(&ticker.best_ask).unwrap_or_default(),
                                    bid_size: Decimal::from_str(&ticker.best_bid_qty)
                                        .unwrap_or_default(),
                                    ask_size: Decimal::from_str(&ticker.best_ask_qty)
                                        .unwrap_or_default(),
                                    last_price: Decimal::from_str(&ticker.last_price)
                                        .unwrap_or_default(),
                                    last_size: Decimal::from_str(&ticker.last_qty)
                                        .unwrap_or_default(),
                                    volume: Decimal::from_str(&ticker.volume).unwrap_or_default(),
                                    timestamp: Utc::now(),
                                    source: "binance".to_string(),
                                };
                                let _ = quote_tx.send(quote);
                            }
                        }
                    }
                    Ok(Message::Ping(data)) => {
                        let _ = write.send(Message::Pong(data)).await;
                    }
                    Err(e) => {
                        tracing::error!("Binance WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
            tracing::warn!("Binance WebSocket disconnected");
        });

        Ok(())
    }
}

#[async_trait]
impl MarketDataProvider for BinanceProvider {
    fn name(&self) -> &str {
        "binance"
    }

    fn supported_assets(&self) -> Vec<AssetClass> {
        vec![AssetClass::Cryptocurrency]
    }

    async fn get_quote(&self, symbol: &Symbol) -> ProviderResult<Quote> {
        let binance_symbol = Self::to_binance_symbol(symbol);
        let url = format!(
            "{}/api/v3/ticker/bookTicker?symbol={}",
            BINANCE_REST_URL, binance_symbol
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(ProviderError::SymbolNotFound(symbol.ticker.clone()));
        }

        let ticker: BinanceBookTicker = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        // Get 24h ticker for volume and last price
        let url_24h = format!(
            "{}/api/v3/ticker/24hr?symbol={}",
            BINANCE_REST_URL, binance_symbol
        );

        let response_24h = self
            .client
            .get(&url_24h)
            .send()
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        let ticker_24h: Binance24hTicker = response_24h
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        Ok(Quote {
            symbol: symbol.clone(),
            bid: Decimal::from_str(&ticker.bid_price).unwrap_or_default(),
            ask: Decimal::from_str(&ticker.ask_price).unwrap_or_default(),
            bid_size: Decimal::from_str(&ticker.bid_qty).unwrap_or_default(),
            ask_size: Decimal::from_str(&ticker.ask_qty).unwrap_or_default(),
            last_price: Decimal::from_str(&ticker_24h.last_price).unwrap_or_default(),
            last_size: Decimal::ZERO,
            volume: Decimal::from_str(&ticker_24h.volume).unwrap_or_default(),
            timestamp: Utc::now(),
            source: "binance".to_string(),
        })
    }

    async fn get_orderbook(
        &self,
        symbol: &Symbol,
        depth: u32,
    ) -> ProviderResult<OrderBookSnapshot> {
        let binance_symbol = Self::to_binance_symbol(symbol);
        let limit = depth.min(1000);
        let url = format!(
            "{}/api/v3/depth?symbol={}&limit={}",
            BINANCE_REST_URL, binance_symbol, limit
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        let book: BinanceOrderBook = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let bids: Vec<OrderBookLevel> = book
            .bids
            .into_iter()
            .map(|level| OrderBookLevel {
                price: Decimal::from_str(&level[0]).unwrap_or_default(),
                quantity: Decimal::from_str(&level[1]).unwrap_or_default(),
                order_count: None,
            })
            .collect();

        let asks: Vec<OrderBookLevel> = book
            .asks
            .into_iter()
            .map(|level| OrderBookLevel {
                price: Decimal::from_str(&level[0]).unwrap_or_default(),
                quantity: Decimal::from_str(&level[1]).unwrap_or_default(),
                order_count: None,
            })
            .collect();

        Ok(OrderBookSnapshot {
            symbol: symbol.clone(),
            bids,
            asks,
            timestamp: Utc::now(),
            sequence: book.last_update_id,
        })
    }

    async fn get_candles(&self, request: CandleRequest) -> ProviderResult<Vec<Candle>> {
        let binance_symbol = Self::to_binance_symbol(&request.symbol);
        let interval = match request.interval {
            CandleInterval::OneMinute => "1m",
            CandleInterval::FiveMinutes => "5m",
            CandleInterval::FifteenMinutes => "15m",
            CandleInterval::OneHour => "1h",
            CandleInterval::FourHours => "4h",
            CandleInterval::OneDay => "1d",
            CandleInterval::OneWeek => "1w",
        };

        let limit = request.limit.unwrap_or(500).min(1000);
        let url = format!(
            "{}/api/v3/klines?symbol={}&interval={}&startTime={}&endTime={}&limit={}",
            BINANCE_REST_URL,
            binance_symbol,
            interval,
            request.start.timestamp_millis(),
            request.end.timestamp_millis(),
            limit
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        let klines: Vec<Vec<serde_json::Value>> = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let candles: Vec<Candle> = klines
            .into_iter()
            .filter_map(|k| {
                let timestamp_ms = k.get(0)?.as_i64()?;
                Some(Candle {
                    symbol: request.symbol.clone(),
                    open: Decimal::from_str(k.get(1)?.as_str()?).ok()?,
                    high: Decimal::from_str(k.get(2)?.as_str()?).ok()?,
                    low: Decimal::from_str(k.get(3)?.as_str()?).ok()?,
                    close: Decimal::from_str(k.get(4)?.as_str()?).ok()?,
                    volume: Decimal::from_str(k.get(5)?.as_str()?).ok()?,
                    timestamp: Utc.timestamp_millis_opt(timestamp_ms).single()?,
                    interval_seconds: request.interval.to_seconds(),
                })
            })
            .collect();

        Ok(candles)
    }
}

// Binance API response types
#[derive(Debug, Deserialize)]
struct BinanceStreamWrapper {
    stream: String,
    data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct BinanceTicker {
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "b")]
    best_bid: String,
    #[serde(rename = "B")]
    best_bid_qty: String,
    #[serde(rename = "a")]
    best_ask: String,
    #[serde(rename = "A")]
    best_ask_qty: String,
    #[serde(rename = "c")]
    last_price: String,
    #[serde(rename = "Q")]
    last_qty: String,
    #[serde(rename = "v")]
    volume: String,
}

#[derive(Debug, Deserialize)]
struct BinanceBookTicker {
    symbol: String,
    #[serde(rename = "bidPrice")]
    bid_price: String,
    #[serde(rename = "bidQty")]
    bid_qty: String,
    #[serde(rename = "askPrice")]
    ask_price: String,
    #[serde(rename = "askQty")]
    ask_qty: String,
}

#[derive(Debug, Deserialize)]
struct Binance24hTicker {
    symbol: String,
    #[serde(rename = "lastPrice")]
    last_price: String,
    volume: String,
    #[serde(rename = "priceChangePercent")]
    price_change_percent: String,
}

#[derive(Debug, Deserialize)]
struct BinanceOrderBook {
    #[serde(rename = "lastUpdateId")]
    last_update_id: u64,
    bids: Vec<Vec<String>>,
    asks: Vec<Vec<String>>,
}

impl Default for BinanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_conversion() {
        let symbol = Symbol::crypto("BTC");
        assert_eq!(BinanceProvider::to_binance_symbol(&symbol), "BTCUSDT");
    }

    #[test]
    fn test_from_binance_symbol() {
        let symbol = BinanceProvider::from_binance_symbol("ETHUSDT");
        assert_eq!(symbol.ticker, "ETH");
    }
}
