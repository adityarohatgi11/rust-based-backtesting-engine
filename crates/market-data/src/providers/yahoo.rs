//! Yahoo Finance market data provider
//!
//! Free stock market data (unofficial API).
//! Note: This uses an unofficial API and may break without notice.

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;

use common::types::asset::{AssetClass, Symbol};
use common::types::market::{Candle, CandleInterval, OrderBookLevel, OrderBookSnapshot, Quote};

use super::traits::{CandleRequest, MarketDataProvider, ProviderError, ProviderResult};

const YAHOO_FINANCE_URL: &str = "https://query1.finance.yahoo.com";

/// Yahoo Finance market data provider
pub struct YahooFinanceProvider {
    client: reqwest::Client,
}

impl YahooFinanceProvider {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)")
                .build()
                .unwrap_or_default(),
        }
    }

    /// Convert interval to Yahoo format
    fn interval_to_yahoo(interval: CandleInterval) -> &'static str {
        match interval {
            CandleInterval::OneMinute => "1m",
            CandleInterval::FiveMinutes => "5m",
            CandleInterval::FifteenMinutes => "15m",
            CandleInterval::OneHour => "1h",
            CandleInterval::FourHours => "4h", // Yahoo doesn't have 4h, use 1h
            CandleInterval::OneDay => "1d",
            CandleInterval::OneWeek => "1wk",
        }
    }
}

#[async_trait]
impl MarketDataProvider for YahooFinanceProvider {
    fn name(&self) -> &str {
        "yahoo"
    }

    fn supported_assets(&self) -> Vec<AssetClass> {
        vec![AssetClass::Stock, AssetClass::Etf]
    }

    async fn get_quote(&self, symbol: &Symbol) -> ProviderResult<Quote> {
        let url = format!(
            "{}/v8/finance/chart/{}?interval=1d&range=1d",
            YAHOO_FINANCE_URL, symbol.ticker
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

        let data: YahooChartResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let result = data
            .chart
            .result
            .first()
            .ok_or_else(|| ProviderError::SymbolNotFound(symbol.ticker.clone()))?;

        let meta = &result.meta;
        let quote_data = result.indicators.quote.first();

        let (last_price, volume) = if let Some(q) = quote_data {
            let last_price = q.close.last().and_then(|p| *p).unwrap_or(0.0);
            let volume = q.volume.last().and_then(|v| *v).unwrap_or(0);
            (last_price, volume)
        } else {
            (meta.regular_market_price, 0)
        };

        Ok(Quote {
            symbol: symbol.clone(),
            bid: Decimal::from_f64_retain(meta.regular_market_price * 0.9999).unwrap_or_default(),
            ask: Decimal::from_f64_retain(meta.regular_market_price * 1.0001).unwrap_or_default(),
            bid_size: Decimal::from(100),
            ask_size: Decimal::from(100),
            last_price: Decimal::from_f64_retain(last_price).unwrap_or_default(),
            last_size: Decimal::ZERO,
            volume: Decimal::from(volume),
            timestamp: Utc::now(),
            source: "yahoo".to_string(),
        })
    }

    async fn get_orderbook(
        &self,
        symbol: &Symbol,
        _depth: u32,
    ) -> ProviderResult<OrderBookSnapshot> {
        // Yahoo Finance doesn't provide order book data
        // Return a synthetic order book based on current price
        let quote = self.get_quote(symbol).await?;

        let spread = quote.last_price * Decimal::from_str("0.001").unwrap();
        let mid = quote.last_price;

        let mut bids = Vec::new();
        let mut asks = Vec::new();

        for i in 1..=5 {
            let offset = spread * Decimal::from(i);
            bids.push(OrderBookLevel {
                price: mid - offset,
                quantity: Decimal::from(100 * i),
                order_count: Some(i as u32),
            });
            asks.push(OrderBookLevel {
                price: mid + offset,
                quantity: Decimal::from(100 * i),
                order_count: Some(i as u32),
            });
        }

        Ok(OrderBookSnapshot {
            symbol: symbol.clone(),
            bids,
            asks,
            timestamp: Utc::now(),
            sequence: 0,
        })
    }

    async fn get_candles(&self, request: CandleRequest) -> ProviderResult<Vec<Candle>> {
        let interval = Self::interval_to_yahoo(request.interval);
        let period1 = request.start.timestamp();
        let period2 = request.end.timestamp();

        let url = format!(
            "{}/v8/finance/chart/{}?interval={}&period1={}&period2={}",
            YAHOO_FINANCE_URL, request.symbol.ticker, interval, period1, period2
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProviderError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(ProviderError::SymbolNotFound(request.symbol.ticker.clone()));
        }

        let data: YahooChartResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let result = data
            .chart
            .result
            .first()
            .ok_or_else(|| ProviderError::SymbolNotFound(request.symbol.ticker.clone()))?;

        let timestamps = &result.timestamp;
        let quote_data = result
            .indicators
            .quote
            .first()
            .ok_or_else(|| ProviderError::InvalidResponse("No quote data".to_string()))?;

        let candles: Vec<Candle> = timestamps
            .iter()
            .enumerate()
            .filter_map(|(i, &ts)| {
                let open = quote_data.open.get(i)?.as_ref()?;
                let high = quote_data.high.get(i)?.as_ref()?;
                let low = quote_data.low.get(i)?.as_ref()?;
                let close = quote_data.close.get(i)?.as_ref()?;
                let volume = quote_data.volume.get(i)?.unwrap_or(0);

                Some(Candle {
                    symbol: request.symbol.clone(),
                    open: Decimal::from_f64_retain(*open)?,
                    high: Decimal::from_f64_retain(*high)?,
                    low: Decimal::from_f64_retain(*low)?,
                    close: Decimal::from_f64_retain(*close)?,
                    volume: Decimal::from(volume),
                    timestamp: Utc.timestamp_opt(ts, 0).single()?,
                    interval_seconds: request.interval.to_seconds(),
                })
            })
            .collect();

        Ok(candles)
    }
}

// Yahoo Finance API response types
#[derive(Debug, Deserialize)]
struct YahooChartResponse {
    chart: YahooChart,
}

#[derive(Debug, Deserialize)]
struct YahooChart {
    result: Vec<YahooChartResult>,
    error: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct YahooChartResult {
    meta: YahooMeta,
    timestamp: Vec<i64>,
    indicators: YahooIndicators,
}

#[derive(Debug, Deserialize)]
struct YahooMeta {
    currency: String,
    symbol: String,
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: f64,
    #[serde(rename = "previousClose")]
    previous_close: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct YahooIndicators {
    quote: Vec<YahooQuote>,
}

#[derive(Debug, Deserialize)]
struct YahooQuote {
    open: Vec<Option<f64>>,
    high: Vec<Option<f64>>,
    low: Vec<Option<f64>>,
    close: Vec<Option<f64>>,
    volume: Vec<Option<u64>>,
}

impl Default for YahooFinanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interval_conversion() {
        assert_eq!(
            YahooFinanceProvider::interval_to_yahoo(CandleInterval::OneDay),
            "1d"
        );
        assert_eq!(
            YahooFinanceProvider::interval_to_yahoo(CandleInterval::OneWeek),
            "1wk"
        );
    }
}
