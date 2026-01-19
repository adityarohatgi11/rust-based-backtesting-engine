//! Python wrappers for core trading types

use pyo3::prelude::*;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Python wrapper for Symbol
#[pyclass(name = "Symbol")]
#[derive(Clone)]
pub struct PySymbol {
    pub inner: common::types::asset::Symbol,
}

#[pymethods]
impl PySymbol {
    /// Create a stock symbol
    #[staticmethod]
    fn stock(ticker: &str) -> Self {
        Self {
            inner: common::types::asset::Symbol::stock(ticker),
        }
    }

    /// Create a crypto symbol (e.g., "BTCUSD")
    #[staticmethod]
    fn crypto(ticker: &str) -> Self {
        Self {
            inner: common::types::asset::Symbol::crypto(ticker),
        }
    }

    /// Get the ticker
    #[getter]
    fn ticker(&self) -> String {
        self.inner.ticker.clone()
    }

    fn __repr__(&self) -> String {
        format!("Symbol('{}')", self.inner.ticker)
    }

    fn __str__(&self) -> String {
        self.inner.ticker.clone()
    }
}

/// Python wrapper for Order
#[pyclass(name = "Order")]
#[derive(Clone)]
pub struct PyOrder {
    pub symbol: String,
    pub side: String,
    pub quantity: f64,
    pub order_type: String,
    pub limit_price: Option<f64>,
}

#[pymethods]
impl PyOrder {
    #[new]
    #[pyo3(signature = (symbol, side, quantity, order_type="market", limit_price=None))]
    fn new(
        symbol: &str,
        side: &str,
        quantity: f64,
        order_type: &str,
        limit_price: Option<f64>,
    ) -> Self {
        Self {
            symbol: symbol.to_string(),
            side: side.to_lowercase(),
            quantity,
            order_type: order_type.to_lowercase(),
            limit_price,
        }
    }

    #[getter]
    fn symbol(&self) -> &str {
        &self.symbol
    }

    #[getter]
    fn side(&self) -> &str {
        &self.side
    }

    #[getter]
    fn quantity(&self) -> f64 {
        self.quantity
    }

    fn __repr__(&self) -> String {
        format!(
            "Order(symbol='{}', side='{}', qty={}, type='{}')",
            self.symbol, self.side, self.quantity, self.order_type
        )
    }
}

/// Python wrapper for Trade
#[pyclass(name = "Trade")]
#[derive(Clone)]
pub struct PyTrade {
    #[pyo3(get)]
    pub symbol: String,
    #[pyo3(get)]
    pub price: f64,
    #[pyo3(get)]
    pub quantity: f64,
    #[pyo3(get)]
    pub side: String,
    #[pyo3(get)]
    pub timestamp: String,
}

#[pymethods]
impl PyTrade {
    fn __repr__(&self) -> String {
        format!(
            "Trade(symbol='{}', price={}, qty={}, side='{}')",
            self.symbol, self.price, self.quantity, self.side
        )
    }
}

/// Python wrapper for Candle (OHLCV data)
#[pyclass(name = "Candle")]
#[derive(Clone)]
pub struct PyCandle {
    #[pyo3(get)]
    pub timestamp: i64,
    #[pyo3(get)]
    pub open: f64,
    #[pyo3(get)]
    pub high: f64,
    #[pyo3(get)]
    pub low: f64,
    #[pyo3(get)]
    pub close: f64,
    #[pyo3(get)]
    pub volume: f64,
}

#[pymethods]
impl PyCandle {
    #[new]
    fn new(timestamp: i64, open: f64, high: f64, low: f64, close: f64, volume: f64) -> Self {
        Self {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Candle(ts={}, o={:.2}, h={:.2}, l={:.2}, c={:.2}, v={:.0})",
            self.timestamp, self.open, self.high, self.low, self.close, self.volume
        )
    }
}

impl PyCandle {
    /// Convert to internal Candle type
    pub fn to_internal(&self) -> common::types::market::Candle {
        common::types::market::Candle {
            symbol: common::types::asset::Symbol::stock("UNKNOWN"),
            timestamp: chrono::DateTime::from_timestamp(self.timestamp, 0)
                .unwrap_or_else(|| chrono::Utc::now()),
            open: Decimal::from_str(&self.open.to_string()).unwrap_or_default(),
            high: Decimal::from_str(&self.high.to_string()).unwrap_or_default(),
            low: Decimal::from_str(&self.low.to_string()).unwrap_or_default(),
            close: Decimal::from_str(&self.close.to_string()).unwrap_or_default(),
            volume: Decimal::from_str(&self.volume.to_string()).unwrap_or_default(),
            interval_seconds: 86400, // Daily candles by default
        }
    }
}
