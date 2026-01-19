//! Python bindings for the Rust Trading Engine
//!
//! This crate provides PyO3 bindings exposing core trading functionality to Python:
//! - Order and Trade types
//! - Backtesting engine
//! - Risk metrics calculation
//! - Python strategy plugin support

use pyo3::prelude::*;

mod types;
mod backtest;
mod strategy;
mod ipc;

use types::*;
use backtest::*;
use strategy::*;
use ipc::*;

/// Python module for the trading engine
#[pymodule]
fn trading_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Core types
    m.add_class::<PySymbol>()?;
    m.add_class::<PyOrder>()?;
    m.add_class::<PyTrade>()?;
    m.add_class::<PyCandle>()?;
    
    // Backtesting
    m.add_class::<PyBacktestEngine>()?;
    m.add_class::<PyBacktestResult>()?;
    m.add_class::<PyRiskMetrics>()?;
    
    // Strategy plugins
    m.add_class::<PyStrategyRunner>()?;
    
    // IPC client
    m.add_class::<PyTradingClient>()?;
    
    // Version info
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    
    Ok(())
}
