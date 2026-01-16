//! Walk-Forward Optimization Engine
//!
//! Institutional-grade anti-overfitting technique that tests strategies
//! on rolling out-of-sample windows. Used by all major quant funds.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::engine::{BacktestConfig, BacktestEngine, BacktestResult, Strategy};
use common::types::market::Candle;

/// Walk-forward configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkForwardConfig {
    /// Percentage of data for in-sample (training)
    pub in_sample_pct: f64,
    /// Percentage of data for out-of-sample (validation)
    pub out_of_sample_pct: f64,
    /// Number of rolling windows
    pub num_windows: usize,
    /// Use anchored (expanding) windows vs rolling
    pub anchored: bool,
    /// Minimum samples required per window
    pub min_samples: usize,
}

impl Default for WalkForwardConfig {
    fn default() -> Self {
        Self {
            in_sample_pct: 0.70,
            out_of_sample_pct: 0.30,
            num_windows: 5,
            anchored: false,
            min_samples: 30,
        }
    }
}

/// Single walk-forward window result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowResult {
    pub window_index: usize,
    pub in_sample_start: DateTime<Utc>,
    pub in_sample_end: DateTime<Utc>,
    pub out_sample_start: DateTime<Utc>,
    pub out_sample_end: DateTime<Utc>,
    pub in_sample_result: BacktestResult,
    pub out_sample_result: BacktestResult,
    /// Degradation = (IS return - OOS return) / IS return
    pub performance_degradation: f64,
}

/// Walk-forward optimization result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkForwardResult {
    pub strategy_name: String,
    pub config: WalkForwardConfig,
    pub windows: Vec<WindowResult>,

    // Aggregate metrics
    pub avg_in_sample_return: f64,
    pub avg_out_sample_return: f64,
    pub avg_degradation: f64,
    pub consistency_ratio: f64, // % of windows where OOS > 0
    pub robustness_score: f64,  // Composite score

    // Combined OOS equity curve
    pub combined_oos_equity: Vec<(DateTime<Utc>, Decimal)>,
    pub combined_oos_return: f64,
    pub combined_sharpe: f64,
}

/// Walk-Forward Optimization Engine
pub struct WalkForwardEngine {
    backtest_config: BacktestConfig,
    wf_config: WalkForwardConfig,
}

impl WalkForwardEngine {
    pub fn new(backtest_config: BacktestConfig, wf_config: WalkForwardConfig) -> Self {
        Self {
            backtest_config,
            wf_config,
        }
    }

    /// Run walk-forward analysis on strategy
    pub fn run<S: Strategy + Clone>(
        &self,
        strategy: &S,
        candles: &[Candle],
    ) -> Result<WalkForwardResult, String> {
        if candles.len() < self.wf_config.min_samples * 2 {
            return Err("Insufficient data for walk-forward analysis".to_string());
        }

        let total_bars = candles.len();
        let window_size = total_bars / self.wf_config.num_windows;

        if window_size < self.wf_config.min_samples {
            return Err("Window size too small for meaningful analysis".to_string());
        }

        let engine = BacktestEngine::new(self.backtest_config.clone());
        let mut windows = Vec::new();
        let mut combined_oos_equity = Vec::new();

        for i in 0..self.wf_config.num_windows {
            // Calculate window boundaries
            let (is_start, is_end, oos_start, oos_end) = if self.wf_config.anchored {
                // Anchored: IS starts from beginning, grows each window
                let is_end_idx =
                    ((i + 1) as f64 * window_size as f64 * self.wf_config.in_sample_pct) as usize;
                let oos_start_idx = is_end_idx;
                let oos_end_idx = (is_end_idx as f64
                    + window_size as f64 * self.wf_config.out_of_sample_pct)
                    as usize;

                (
                    0,
                    is_end_idx.min(total_bars),
                    oos_start_idx.min(total_bars),
                    oos_end_idx.min(total_bars),
                )
            } else {
                // Rolling: Fixed-size windows that slide forward
                let window_start = i * window_size;
                let is_len = (window_size as f64 * self.wf_config.in_sample_pct) as usize;
                let oos_len = (window_size as f64 * self.wf_config.out_of_sample_pct) as usize;

                let is_end_idx = window_start + is_len;
                let oos_start_idx = is_end_idx;
                let oos_end_idx = oos_start_idx + oos_len;

                (
                    window_start,
                    is_end_idx.min(total_bars),
                    oos_start_idx.min(total_bars),
                    oos_end_idx.min(total_bars),
                )
            };

            if is_end <= is_start || oos_end <= oos_start {
                continue;
            }

            let is_candles = &candles[is_start..is_end];
            let oos_candles = &candles[oos_start..oos_end];

            if is_candles.len() < self.wf_config.min_samples || oos_candles.len() < 10 {
                continue;
            }

            // Run in-sample backtest
            let mut is_strategy = strategy.clone();
            let is_result = engine
                .run(&mut is_strategy, is_candles)
                .map_err(|e| format!("IS backtest failed: {:?}", e))?;

            // Run out-of-sample backtest (fresh strategy instance)
            let mut oos_strategy = strategy.clone();
            let oos_result = engine
                .run(&mut oos_strategy, oos_candles)
                .map_err(|e| format!("OOS backtest failed: {:?}", e))?;

            // Calculate performance degradation
            let is_return: f64 = is_result
                .total_return_pct
                .to_string()
                .parse()
                .unwrap_or(0.0);
            let oos_return: f64 = oos_result
                .total_return_pct
                .to_string()
                .parse()
                .unwrap_or(0.0);

            let degradation = if is_return.abs() > 0.01 {
                (is_return - oos_return) / is_return.abs()
            } else {
                0.0
            };

            // Collect OOS equity for combined curve
            for eq_point in &oos_result.equity_curve {
                combined_oos_equity.push((eq_point.timestamp, eq_point.equity));
            }

            windows.push(WindowResult {
                window_index: i,
                in_sample_start: is_candles.first().unwrap().timestamp,
                in_sample_end: is_candles.last().unwrap().timestamp,
                out_sample_start: oos_candles.first().unwrap().timestamp,
                out_sample_end: oos_candles.last().unwrap().timestamp,
                in_sample_result: is_result,
                out_sample_result: oos_result,
                performance_degradation: degradation,
            });
        }

        if windows.is_empty() {
            return Err("No valid windows generated".to_string());
        }

        // Calculate aggregate metrics
        let avg_is_return: f64 = windows
            .iter()
            .map(|w| {
                w.in_sample_result
                    .total_return_pct
                    .to_string()
                    .parse::<f64>()
                    .unwrap_or(0.0)
            })
            .sum::<f64>()
            / windows.len() as f64;

        let avg_oos_return: f64 = windows
            .iter()
            .map(|w| {
                w.out_sample_result
                    .total_return_pct
                    .to_string()
                    .parse::<f64>()
                    .unwrap_or(0.0)
            })
            .sum::<f64>()
            / windows.len() as f64;

        let avg_degradation: f64 = windows
            .iter()
            .map(|w| w.performance_degradation)
            .sum::<f64>()
            / windows.len() as f64;

        let profitable_windows = windows
            .iter()
            .filter(|w| {
                w.out_sample_result
                    .total_return_pct
                    .to_string()
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    > 0.0
            })
            .count();

        let consistency_ratio = profitable_windows as f64 / windows.len() as f64;

        // Robustness score: weighted combination of metrics
        // Higher is better: low degradation, high consistency, positive OOS returns
        let robustness_score = (consistency_ratio * 40.0)
            + (if avg_oos_return > 0.0 { 30.0 } else { 0.0 })
            + ((1.0 - avg_degradation.abs().min(1.0)) * 30.0);

        // Calculate combined OOS Sharpe
        let equity_values: Vec<f64> = combined_oos_equity
            .iter()
            .map(|(_, eq)| eq.to_string().parse().unwrap_or(0.0))
            .collect();

        let returns: Vec<f64> = equity_values
            .windows(2)
            .map(|w| {
                if w[0] > 0.0 {
                    (w[1] - w[0]) / w[0]
                } else {
                    0.0
                }
            })
            .collect();

        let combined_sharpe = if !returns.is_empty() {
            let mean: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance: f64 =
                returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / returns.len() as f64;
            let std_dev = variance.sqrt();
            if std_dev > 1e-10 {
                (mean * 252.0_f64.sqrt()) / std_dev
            } else {
                0.0
            }
        } else {
            0.0
        };

        let combined_oos_return = if !equity_values.is_empty() && equity_values[0] > 0.0 {
            ((equity_values.last().unwrap_or(&1.0) / equity_values[0]) - 1.0) * 100.0
        } else {
            0.0
        };

        Ok(WalkForwardResult {
            strategy_name: strategy.name().to_string(),
            config: self.wf_config.clone(),
            windows,
            avg_in_sample_return: avg_is_return,
            avg_out_sample_return: avg_oos_return,
            avg_degradation,
            consistency_ratio,
            robustness_score,
            combined_oos_equity,
            combined_oos_return,
            combined_sharpe,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_candles(n: usize) -> Vec<Candle> {
        let base_time = Utc::now();
        (0..n)
            .map(|i| {
                let price = dec!(100) + Decimal::from((i % 20) as i32) - dec!(10);
                Candle {
                    symbol: common::types::asset::Symbol::stock("TEST"),
                    open: price,
                    high: price + dec!(2),
                    low: price - dec!(2),
                    close: price + Decimal::from((i % 3) as i32 - 1),
                    volume: dec!(1000000),
                    timestamp: base_time + chrono::Duration::days(i as i64),
                    interval_seconds: 86400,
                }
            })
            .collect()
    }

    #[test]
    fn test_walk_forward_config_default() {
        let config = WalkForwardConfig::default();
        assert_eq!(config.num_windows, 5);
        assert!((config.in_sample_pct - 0.70).abs() < 0.01);
    }
}
