//! Asset types and symbols
//!
//! Defines the core asset classes supported by the trading engine.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Supported asset classes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssetClass {
    /// Common stocks
    Stock,
    /// Exchange-traded funds
    Etf,
    /// Cryptocurrencies
    Cryptocurrency,
    /// Fixed income bonds
    Bond,
    /// Options contracts
    Option,
    /// Futures contracts
    Future,
}

impl fmt::Display for AssetClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssetClass::Stock => write!(f, "Stock"),
            AssetClass::Etf => write!(f, "ETF"),
            AssetClass::Cryptocurrency => write!(f, "Crypto"),
            AssetClass::Bond => write!(f, "Bond"),
            AssetClass::Option => write!(f, "Option"),
            AssetClass::Future => write!(f, "Future"),
        }
    }
}

/// Supported exchanges
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Exchange {
    // US Stock Exchanges
    Nyse,
    Nasdaq,
    Amex,

    // Crypto Exchanges
    Binance,
    Coinbase,
    Kraken,

    // International (future expansion)
    Lse,  // London
    Tse,  // Tokyo
    Hkex, // Hong Kong

    // Internal/Simulated
    Internal,
}

impl fmt::Display for Exchange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Exchange::Nyse => write!(f, "NYSE"),
            Exchange::Nasdaq => write!(f, "NASDAQ"),
            Exchange::Amex => write!(f, "AMEX"),
            Exchange::Binance => write!(f, "Binance"),
            Exchange::Coinbase => write!(f, "Coinbase"),
            Exchange::Kraken => write!(f, "Kraken"),
            Exchange::Lse => write!(f, "LSE"),
            Exchange::Tse => write!(f, "TSE"),
            Exchange::Hkex => write!(f, "HKEX"),
            Exchange::Internal => write!(f, "Internal"),
        }
    }
}

/// Supported currencies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    #[default]
    Usd,
    Eur,
    Gbp,
    Jpy,
    Cny,
    Btc,
    Eth,
    Usdt,
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Currency::Usd => write!(f, "USD"),
            Currency::Eur => write!(f, "EUR"),
            Currency::Gbp => write!(f, "GBP"),
            Currency::Jpy => write!(f, "JPY"),
            Currency::Cny => write!(f, "CNY"),
            Currency::Btc => write!(f, "BTC"),
            Currency::Eth => write!(f, "ETH"),
            Currency::Usdt => write!(f, "USDT"),
        }
    }
}

/// A trading symbol representing a specific asset
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Symbol {
    /// The ticker symbol (e.g., "AAPL", "BTC", "SPY")
    pub ticker: String,

    /// The asset class
    pub asset_class: AssetClass,

    /// The primary exchange
    pub exchange: Exchange,

    /// The quote currency
    pub currency: Currency,
}

impl Symbol {
    /// Create a new symbol
    pub fn new(
        ticker: impl Into<String>,
        asset_class: AssetClass,
        exchange: Exchange,
        currency: Currency,
    ) -> Self {
        Self {
            ticker: ticker.into().to_uppercase(),
            asset_class,
            exchange,
            currency,
        }
    }

    /// Create a US stock symbol
    pub fn stock(ticker: impl Into<String>) -> Self {
        Self::new(ticker, AssetClass::Stock, Exchange::Nasdaq, Currency::Usd)
    }

    /// Create a crypto symbol (defaults to Binance, USDT pair)
    pub fn crypto(ticker: impl Into<String>) -> Self {
        Self::new(
            ticker,
            AssetClass::Cryptocurrency,
            Exchange::Binance,
            Currency::Usdt,
        )
    }

    /// Create an ETF symbol
    pub fn etf(ticker: impl Into<String>) -> Self {
        Self::new(ticker, AssetClass::Etf, Exchange::Nasdaq, Currency::Usd)
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ticker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_creation() {
        let aapl = Symbol::stock("aapl");
        assert_eq!(aapl.ticker, "AAPL");
        assert_eq!(aapl.asset_class, AssetClass::Stock);
        assert_eq!(aapl.currency, Currency::Usd);
    }

    #[test]
    fn test_crypto_symbol() {
        let btc = Symbol::crypto("btc");
        assert_eq!(btc.ticker, "BTC");
        assert_eq!(btc.asset_class, AssetClass::Cryptocurrency);
        assert_eq!(btc.exchange, Exchange::Binance);
    }

    #[test]
    fn test_symbol_display() {
        let spy = Symbol::etf("SPY");
        assert_eq!(format!("{}", spy), "SPY");
    }
}
