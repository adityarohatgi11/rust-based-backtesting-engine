//! Python bindings for the backtesting engine

use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;
use pyo3::types::PyDict;
use rust_decimal::prelude::ToPrimitive;
use crate::types::PyCandle;

/// Backtest result returned to Python
#[pyclass(name = "BacktestResult")]
#[derive(Clone)]
pub struct PyBacktestResult {
    #[pyo3(get)]
    pub total_return: f64,
    #[pyo3(get)]
    pub sharpe_ratio: f64,
    #[pyo3(get)]
    pub sortino_ratio: f64,
    #[pyo3(get)]
    pub max_drawdown: f64,
    #[pyo3(get)]
    pub win_rate: f64,
    #[pyo3(get)]
    pub total_trades: i32,
    #[pyo3(get)]
    pub profit_factor: f64,
    #[pyo3(get)]
    pub final_equity: f64,
}

#[pymethods]
impl PyBacktestResult {
    fn __repr__(&self) -> String {
        format!(
            "BacktestResult(return={:.2}%, sharpe={:.2}, max_dd={:.2}%, trades={})",
            self.total_return * 100.0,
            self.sharpe_ratio,
            self.max_drawdown * 100.0,
            self.total_trades
        )
    }
    
    /// Convert to dictionary
    fn to_dict(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let dict = PyDict::new_bound(py);
        dict.set_item("total_return", self.total_return)?;
        dict.set_item("sharpe_ratio", self.sharpe_ratio)?;
        dict.set_item("sortino_ratio", self.sortino_ratio)?;
        dict.set_item("max_drawdown", self.max_drawdown)?;
        dict.set_item("win_rate", self.win_rate)?;
        dict.set_item("total_trades", self.total_trades)?;
        dict.set_item("profit_factor", self.profit_factor)?;
        dict.set_item("final_equity", self.final_equity)?;
        Ok(dict.into())
    }
}

/// Risk metrics calculator
#[pyclass(name = "RiskMetrics")]
pub struct PyRiskMetrics {
    #[pyo3(get)]
    pub var_95: f64,
    #[pyo3(get)]
    pub var_99: f64,
    #[pyo3(get)]
    pub cvar_95: f64,
    #[pyo3(get)]
    pub cvar_99: f64,
    #[pyo3(get)]
    pub calmar_ratio: f64,
    #[pyo3(get)]
    pub omega_ratio: f64,
    #[pyo3(get)]
    pub beta: Option<f64>,
    #[pyo3(get)]
    pub alpha: Option<f64>,
}

#[pymethods]
impl PyRiskMetrics {
    fn __repr__(&self) -> String {
        format!(
            "RiskMetrics(VaR95={:.2}%, CVaR95={:.2}%, Calmar={:.2})",
            self.var_95 * 100.0,
            self.cvar_95 * 100.0,
            self.calmar_ratio
        )
    }
}

/// Calculate omega ratio locally since it's in a submodule
fn calculate_omega_ratio(returns: &[f64], threshold: f64) -> f64 {
    if returns.is_empty() {
        return 1.0;
    }

    let gains: f64 = returns
        .iter()
        .map(|&r| if r > threshold { r - threshold } else { 0.0 })
        .sum();

    let losses: f64 = returns
        .iter()
        .map(|&r| if r < threshold { threshold - r } else { 0.0 })
        .sum();

    if losses < 1e-10 {
        return if gains > 0.0 { f64::INFINITY } else { 1.0 };
    }

    gains / losses
}

/// Python backtesting engine
#[pyclass(name = "BacktestEngine")]
pub struct PyBacktestEngine {
    initial_capital: f64,
    fee_rate: f64,
}

#[pymethods]
impl PyBacktestEngine {
    #[new]
    #[pyo3(signature = (initial_capital=100000.0, fee_rate=0.001))]
    fn new(initial_capital: f64, fee_rate: f64) -> Self {
        Self {
            initial_capital,
            fee_rate,
        }
    }

    /// Run a backtest with a built-in strategy
    #[pyo3(signature = (_symbol, strategy, candles, params=None))]
    fn run_backtest(
        &self,
        _symbol: &str,
        strategy: &str,
        candles: Vec<PyCandle>,
        params: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<PyBacktestResult> {
        if candles.len() < 20 {
            return Err(PyValueError::new_err("Need at least 20 candles for backtest"));
        }

        // Convert candles to internal format
        let internal_candles: Vec<common::types::market::Candle> = candles
            .iter()
            .map(|c| c.to_internal())
            .collect();

        // Parse strategy parameters
        let short_period = params
            .and_then(|p| p.get_item("short_period").ok().flatten())
            .and_then(|v| v.extract::<usize>().ok())
            .unwrap_or(10);
        let long_period = params
            .and_then(|p| p.get_item("long_period").ok().flatten())
            .and_then(|v| v.extract::<usize>().ok())
            .unwrap_or(20);

        // Run backtest using the quant engine
        let config = quant::backtesting::BacktestConfig {
            initial_capital: rust_decimal::Decimal::try_from(self.initial_capital)
                .unwrap_or_default(),
            fee_rate: rust_decimal::Decimal::try_from(self.fee_rate)
                .unwrap_or_default(),
            slippage: rust_decimal::Decimal::try_from(0.0005).unwrap_or_default(),
            max_position_pct: rust_decimal::Decimal::try_from(0.25).unwrap_or_default(),
            allow_short: false,
        };

        let mut strategy_impl: Box<dyn quant::backtesting::Strategy> = match strategy {
            "sma_crossover" => Box::new(quant::backtesting::SmaCrossoverStrategy::new(short_period, long_period)),
            "rsi" => Box::new(quant::backtesting::RsiStrategy::new(
                long_period,
                rust_decimal::Decimal::try_from(30.0).unwrap_or_default(),
                rust_decimal::Decimal::try_from(70.0).unwrap_or_default(),
            )),
            _ => return Err(PyValueError::new_err(format!("Unknown strategy: {}. Available: sma_crossover, rsi", strategy))),
        };

        let engine = quant::backtesting::BacktestEngine::new(config);
        
        match engine.run(&mut *strategy_impl, &internal_candles) {
            Ok(result) => Ok(PyBacktestResult {
                total_return: result.total_return_pct.to_f64().unwrap_or(0.0) / 100.0,
                sharpe_ratio: result.sharpe_ratio,
                sortino_ratio: result.sortino_ratio,
                max_drawdown: result.max_drawdown_pct.to_f64().unwrap_or(0.0) / 100.0,
                win_rate: result.win_rate,
                total_trades: result.total_trades as i32,
                profit_factor: result.profit_factor,
                final_equity: result.final_equity.to_f64().unwrap_or(0.0),
            }),
            Err(e) => Err(PyValueError::new_err(format!("Backtest failed: {}", e))),
        }
    }

    /// Get list of available strategies
    #[staticmethod]
    fn available_strategies() -> Vec<&'static str> {
        vec!["sma_crossover", "rsi"]
    }

    /// Calculate risk metrics from returns
    #[staticmethod]
    fn calculate_risk_metrics(returns: Vec<f64>) -> PyResult<PyRiskMetrics> {
        if returns.len() < 10 {
            return Err(PyValueError::new_err("Need at least 10 return values"));
        }

        let var_95 = quant::backtesting::calculate_var(&returns, 0.95);
        let var_99 = quant::backtesting::calculate_var(&returns, 0.99);
        let cvar_95 = quant::backtesting::calculate_cvar(&returns, 0.95);
        let cvar_99 = quant::backtesting::calculate_cvar(&returns, 0.99);

        // Calculate annualized return and max drawdown for calmar
        let total_return: f64 = returns.iter().map(|r| 1.0 + r).product::<f64>() - 1.0;
        let annualized = total_return * (252.0 / returns.len() as f64);
        
        // Simple max drawdown calculation
        let mut peak = 1.0;
        let mut max_dd = 0.0;
        let mut equity = 1.0;
        for r in &returns {
            equity *= 1.0 + r;
            if equity > peak {
                peak = equity;
            }
            let dd = (peak - equity) / peak;
            if dd > max_dd {
                max_dd = dd;
            }
        }

        Ok(PyRiskMetrics {
            var_95,
            var_99,
            cvar_95,
            cvar_99,
            calmar_ratio: if max_dd > 0.0 { annualized / max_dd } else { 0.0 },
            omega_ratio: calculate_omega_ratio(&returns, 0.0),
            beta: None,
            alpha: None,
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "BacktestEngine(capital={:.0}, fee={:.2}%)",
            self.initial_capital,
            self.fee_rate * 100.0
        )
    }
}
