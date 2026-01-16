//! Quantitative Analysis and Backtesting Engine
//!
//! This crate provides advanced quantitative tools for algorithmic trading:
//!
//! ## Modules
//!
//! - **backtesting** - Strategy evaluation with historical data
//!   - Monte Carlo simulations for robustness testing
//!   - Walk-forward optimization
//!   - Risk metrics (VaR, CVaR, Sharpe, Sortino)
//!   - ML signal generation
//!   - Factor models and regime detection
//!
//! ## Example
//!
//! ```ignore
//! use quant::backtesting::{BacktestEngine, BacktestConfig};
//!
//! let config = BacktestConfig::default();
//! let engine = BacktestEngine::new(config);
//! let result = engine.run(&mut strategy, &candles)?;
//! ```

pub mod backtesting;
