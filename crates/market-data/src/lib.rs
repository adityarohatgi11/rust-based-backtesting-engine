//! Market data service for real-time and historical data
//!
//! Provides integrations with multiple market data providers:
//! - Binance (crypto - free real-time)
//! - Yahoo Finance (stocks - free)
//! - Alpha Vantage (stocks - free tier)

pub mod aggregator;
pub mod cache;
pub mod feeds;
pub mod providers;
pub mod service;
pub mod symbols;

pub use providers::traits::{CandleRequest, MarketDataProvider, ProviderError};
pub use service::MarketDataService;
pub use symbols::{all_symbols, symbol_count, MAJOR_ETFS, SP500_TOP_100};
