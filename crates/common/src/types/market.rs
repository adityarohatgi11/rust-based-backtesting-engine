//! Market data types
//!
//! Defines market data structures like quotes, candles, and order book snapshots.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::asset::Symbol;

/// A price quote for a symbol
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    /// The symbol this quote is for
    pub symbol: Symbol,

    /// Best bid price
    pub bid: Decimal,

    /// Best ask price
    pub ask: Decimal,

    /// Size available at bid
    pub bid_size: Decimal,

    /// Size available at ask
    pub ask_size: Decimal,

    /// Last traded price
    pub last_price: Decimal,

    /// Last traded size
    pub last_size: Decimal,

    /// Volume for the day
    pub volume: Decimal,

    /// Quote timestamp
    pub timestamp: DateTime<Utc>,

    /// Data source
    pub source: String,
}

impl Quote {
    /// Calculate the bid-ask spread
    pub fn spread(&self) -> Decimal {
        self.ask - self.bid
    }

    /// Calculate the mid-price
    pub fn mid_price(&self) -> Decimal {
        (self.bid + self.ask) / Decimal::from(2)
    }

    /// Calculate spread as a percentage of mid-price
    pub fn spread_percent(&self) -> Decimal {
        let mid = self.mid_price();
        if mid.is_zero() {
            Decimal::ZERO
        } else {
            (self.spread() / mid) * Decimal::from(100)
        }
    }
}

/// OHLCV candlestick data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    /// The symbol
    pub symbol: Symbol,

    /// Opening price
    pub open: Decimal,

    /// Highest price
    pub high: Decimal,

    /// Lowest price
    pub low: Decimal,

    /// Closing price
    pub close: Decimal,

    /// Trading volume
    pub volume: Decimal,

    /// Candle start time
    pub timestamp: DateTime<Utc>,

    /// Candle interval in seconds (60 = 1m, 3600 = 1h, etc.)
    pub interval_seconds: u32,
}

impl Candle {
    /// Check if the candle is bullish (close > open)
    pub fn is_bullish(&self) -> bool {
        self.close > self.open
    }

    /// Check if the candle is bearish (close < open)
    pub fn is_bearish(&self) -> bool {
        self.close < self.open
    }

    /// Calculate the body size
    pub fn body_size(&self) -> Decimal {
        (self.close - self.open).abs()
    }

    /// Calculate the full range (high - low)
    pub fn range(&self) -> Decimal {
        self.high - self.low
    }

    /// Calculate percent change
    pub fn change_percent(&self) -> Decimal {
        if self.open.is_zero() {
            Decimal::ZERO
        } else {
            ((self.close - self.open) / self.open) * Decimal::from(100)
        }
    }
}

/// A level in the order book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookLevel {
    /// Price at this level
    pub price: Decimal,

    /// Total quantity at this level
    pub quantity: Decimal,

    /// Number of orders at this level (if available)
    pub order_count: Option<u32>,
}

/// A snapshot of the order book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    /// The symbol
    pub symbol: Symbol,

    /// Bid levels (highest first)
    pub bids: Vec<OrderBookLevel>,

    /// Ask levels (lowest first)
    pub asks: Vec<OrderBookLevel>,

    /// Snapshot timestamp
    pub timestamp: DateTime<Utc>,

    /// Sequence number for ordering updates
    pub sequence: u64,
}

impl OrderBookSnapshot {
    /// Get the best bid price
    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.first().map(|l| l.price)
    }

    /// Get the best ask price
    pub fn best_ask(&self) -> Option<Decimal> {
        self.asks.first().map(|l| l.price)
    }

    /// Calculate the spread
    pub fn spread(&self) -> Option<Decimal> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    /// Get total bid depth
    pub fn bid_depth(&self) -> Decimal {
        self.bids.iter().map(|l| l.quantity).sum()
    }

    /// Get total ask depth
    pub fn ask_depth(&self) -> Decimal {
        self.asks.iter().map(|l| l.quantity).sum()
    }
}

/// Candle interval enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CandleInterval {
    #[serde(rename = "1m")]
    OneMinute,
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "15m")]
    FifteenMinutes,
    #[serde(rename = "1h")]
    OneHour,
    #[serde(rename = "4h")]
    FourHours,
    #[serde(rename = "1d")]
    OneDay,
    #[serde(rename = "1w")]
    OneWeek,
}

impl CandleInterval {
    /// Get the interval in seconds
    pub fn to_seconds(&self) -> u32 {
        match self {
            CandleInterval::OneMinute => 60,
            CandleInterval::FiveMinutes => 300,
            CandleInterval::FifteenMinutes => 900,
            CandleInterval::OneHour => 3600,
            CandleInterval::FourHours => 14400,
            CandleInterval::OneDay => 86400,
            CandleInterval::OneWeek => 604800,
        }
    }

    /// Get the string representation for APIs
    pub fn as_str(&self) -> &'static str {
        match self {
            CandleInterval::OneMinute => "1m",
            CandleInterval::FiveMinutes => "5m",
            CandleInterval::FifteenMinutes => "15m",
            CandleInterval::OneHour => "1h",
            CandleInterval::FourHours => "4h",
            CandleInterval::OneDay => "1d",
            CandleInterval::OneWeek => "1w",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::asset::Symbol;
    use rust_decimal_macros::dec;

    #[test]
    fn test_quote_spread() {
        let quote = Quote {
            symbol: Symbol::stock("AAPL"),
            bid: dec!(149.50),
            ask: dec!(149.52),
            bid_size: dec!(100),
            ask_size: dec!(150),
            last_price: dec!(149.51),
            last_size: dec!(10),
            volume: dec!(1000000),
            timestamp: Utc::now(),
            source: "test".to_string(),
        };

        assert_eq!(quote.spread(), dec!(0.02));
        assert_eq!(quote.mid_price(), dec!(149.51));
    }

    #[test]
    fn test_candle_bullish() {
        let candle = Candle {
            symbol: Symbol::stock("AAPL"),
            open: dec!(150),
            high: dec!(155),
            low: dec!(148),
            close: dec!(153),
            volume: dec!(1000000),
            timestamp: Utc::now(),
            interval_seconds: 3600,
        };

        assert!(candle.is_bullish());
        assert!(!candle.is_bearish());
        assert_eq!(candle.range(), dec!(7));
    }

    #[test]
    fn test_orderbook_best_prices() {
        let snapshot = OrderBookSnapshot {
            symbol: Symbol::stock("AAPL"),
            bids: vec![
                OrderBookLevel {
                    price: dec!(149.50),
                    quantity: dec!(100),
                    order_count: Some(5),
                },
                OrderBookLevel {
                    price: dec!(149.48),
                    quantity: dec!(200),
                    order_count: Some(8),
                },
            ],
            asks: vec![
                OrderBookLevel {
                    price: dec!(149.52),
                    quantity: dec!(150),
                    order_count: Some(3),
                },
                OrderBookLevel {
                    price: dec!(149.55),
                    quantity: dec!(100),
                    order_count: Some(4),
                },
            ],
            timestamp: Utc::now(),
            sequence: 12345,
        };

        assert_eq!(snapshot.best_bid(), Some(dec!(149.50)));
        assert_eq!(snapshot.best_ask(), Some(dec!(149.52)));
        assert_eq!(snapshot.spread(), Some(dec!(0.02)));
    }
}
