//! Python strategy plugin system
//!
//! Allows writing trading strategies in Python that are executed by the Rust engine.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyModule};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;

use crate::types::PyCandle;

/// Signal returned by Python strategies
#[derive(Debug, Clone, PartialEq)]
pub enum Signal {
    Buy,
    Sell,
    Hold,
}

impl Signal {
    fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "BUY" => Signal::Buy,
            "SELL" => Signal::Sell,
            _ => Signal::Hold,
        }
    }
}

/// Python strategy runner
#[pyclass(name = "StrategyRunner")]
pub struct PyStrategyRunner {
    strategy_path: Option<PathBuf>,
    strategy_code: Option<String>,
    params: Arc<RwLock<serde_json::Value>>,
}

#[pymethods]
impl PyStrategyRunner {
    #[new]
    fn new() -> Self {
        Self {
            strategy_path: None,
            strategy_code: None,
            params: Arc::new(RwLock::new(serde_json::json!({}))),
        }
    }

    /// Load strategy from a Python file
    fn load_file(&mut self, path: &str) -> PyResult<()> {
        let path = PathBuf::from(path);
        if !path.exists() {
            return Err(pyo3::exceptions::PyFileNotFoundError::new_err(
                format!("Strategy file not found: {}", path.display())
            ));
        }
        
        let code = std::fs::read_to_string(&path)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
        
        self.strategy_path = Some(path);
        self.strategy_code = Some(code);
        Ok(())
    }

    /// Load strategy from code string
    fn load_code(&mut self, code: &str) -> PyResult<()> {
        self.strategy_code = Some(code.to_string());
        self.strategy_path = None;
        Ok(())
    }

    /// Set strategy parameters
    fn set_params(&mut self, params: &Bound<'_, PyDict>) -> PyResult<()> {
        let json_str = Python::with_gil(|py| -> PyResult<String> {
            let json = py.import_bound("json")?;
            let dumps = json.getattr("dumps")?;
            let result = dumps.call1((params,))?;
            result.extract()
        })?;
        
        let value: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        
        *self.params.write() = value;
        Ok(())
    }

    /// Run strategy on a single candle
    fn on_candle(&self, candle: &PyCandle) -> PyResult<String> {
        let code = self.strategy_code.as_ref()
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("No strategy loaded"))?;
        
        Python::with_gil(|py| {
            // Create a new module for the strategy
            let strategy_module = PyModule::from_code_bound(
                py,
                code,
                "strategy.py",
                "strategy"
            )?;
            
            // Get the Strategy class
            let strategy_class = strategy_module.getattr("Strategy")?;
            
            // Convert params to Python dict
            let params_json = serde_json::to_string(&*self.params.read())
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            let json_module = py.import_bound("json")?;
            let params_dict = json_module.getattr("loads")?.call1((params_json,))?;
            
            // Instantiate the strategy
            let strategy_instance = strategy_class.call1((params_dict,))?;
            
            // Create candle dict
            let candle_dict = PyDict::new_bound(py);
            candle_dict.set_item("timestamp", candle.timestamp)?;
            candle_dict.set_item("open", candle.open)?;
            candle_dict.set_item("high", candle.high)?;
            candle_dict.set_item("low", candle.low)?;
            candle_dict.set_item("close", candle.close)?;
            candle_dict.set_item("volume", candle.volume)?;
            
            // Call on_candle
            let result = strategy_instance.call_method1("on_candle", (candle_dict,))?;
            let signal: String = result.extract()?;
            
            Ok(signal)
        })
    }

    /// Run strategy on multiple candles and return signals
    fn run(&self, candles: Vec<PyCandle>) -> PyResult<Vec<String>> {
        let code = self.strategy_code.as_ref()
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("No strategy loaded"))?;
        
        Python::with_gil(|py| {
            // Create strategy module
            let strategy_module = PyModule::from_code_bound(
                py,
                code,
                "strategy.py",
                "strategy"
            )?;
            
            let strategy_class = strategy_module.getattr("Strategy")?;
            
            // Convert params
            let params_json = serde_json::to_string(&*self.params.read())
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
            let json_module = py.import_bound("json")?;
            let params_dict = json_module.getattr("loads")?.call1((params_json,))?;
            
            let strategy_instance = strategy_class.call1((params_dict,))?;
            
            let mut signals = Vec::with_capacity(candles.len());
            
            for candle in &candles {
                let candle_dict = PyDict::new_bound(py);
                candle_dict.set_item("timestamp", candle.timestamp)?;
                candle_dict.set_item("open", candle.open)?;
                candle_dict.set_item("high", candle.high)?;
                candle_dict.set_item("low", candle.low)?;
                candle_dict.set_item("close", candle.close)?;
                candle_dict.set_item("volume", candle.volume)?;
                
                let result = strategy_instance.call_method1("on_candle", (candle_dict,))?;
                let signal: String = result.extract()?;
                signals.push(signal);
            }
            
            Ok(signals)
        })
    }

    /// Reload strategy from file (hot reload)
    fn reload(&mut self) -> PyResult<()> {
        if let Some(path) = &self.strategy_path {
            let code = std::fs::read_to_string(path)
                .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
            self.strategy_code = Some(code);
            Ok(())
        } else {
            Err(pyo3::exceptions::PyValueError::new_err(
                "Cannot reload: strategy was loaded from code, not file"
            ))
        }
    }

    fn __repr__(&self) -> String {
        match &self.strategy_path {
            Some(p) => format!("StrategyRunner(file='{}')", p.display()),
            None => {
                if self.strategy_code.is_some() {
                    "StrategyRunner(code=...)".to_string()
                } else {
                    "StrategyRunner(empty)".to_string()
                }
            }
        }
    }
}
