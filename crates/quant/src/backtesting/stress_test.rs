//! Stress Testing Module
//!
//! Tests strategies against historical crisis scenarios.
//! Required by regulators and risk management teams.

use chrono::{DateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use super::engine::{BacktestConfig, BacktestEngine, BacktestResult, Strategy};
use common::types::market::Candle;

/// Historical crisis scenarios
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CrisisScenario {
    /// 2008 Financial Crisis (Sep-Nov 2008)
    FinancialCrisis2008,
    /// Flash Crash (May 6, 2010)
    FlashCrash2010,
    /// COVID Market Crash (Feb-Mar 2020)
    CovidCrash2020,
    /// Volmageddon (Feb 5, 2018)
    VolmageddonFeb2018,
    /// China Devaluation (Aug 2015)
    ChinaDevaluation2015,
    /// Dot-com Crash (2000-2002)
    DotcomCrash2000,
    /// Custom scenario
    Custom {
        name: String,
        peak_drawdown: f64,
        duration_days: u32,
        recovery_days: u32,
        volatility_multiplier: f64,
    },
}

impl CrisisScenario {
    pub fn name(&self) -> &str {
        match self {
            CrisisScenario::FinancialCrisis2008 => "2008 Financial Crisis",
            CrisisScenario::FlashCrash2010 => "Flash Crash 2010",
            CrisisScenario::CovidCrash2020 => "COVID-19 Crash",
            CrisisScenario::VolmageddonFeb2018 => "Volmageddon Feb 2018",
            CrisisScenario::ChinaDevaluation2015 => "China Devaluation 2015",
            CrisisScenario::DotcomCrash2000 => "Dot-com Crash 2000",
            CrisisScenario::Custom { name, .. } => name,
        }
    }

    /// Get scenario parameters
    pub fn parameters(&self) -> ScenarioParams {
        match self {
            CrisisScenario::FinancialCrisis2008 => ScenarioParams {
                peak_drawdown: 0.57, // S&P 500 dropped 57%
                crash_duration_days: 60,
                recovery_days: 180,
                volatility_multiplier: 4.0,
                correlation_spike: true,
            },
            CrisisScenario::FlashCrash2010 => ScenarioParams {
                peak_drawdown: 0.09, // 9% in minutes
                crash_duration_days: 1,
                recovery_days: 1,
                volatility_multiplier: 10.0,
                correlation_spike: true,
            },
            CrisisScenario::CovidCrash2020 => ScenarioParams {
                peak_drawdown: 0.34, // 34% drop
                crash_duration_days: 23,
                recovery_days: 140,
                volatility_multiplier: 5.0,
                correlation_spike: true,
            },
            CrisisScenario::VolmageddonFeb2018 => ScenarioParams {
                peak_drawdown: 0.12,
                crash_duration_days: 2,
                recovery_days: 30,
                volatility_multiplier: 8.0,
                correlation_spike: true,
            },
            CrisisScenario::ChinaDevaluation2015 => ScenarioParams {
                peak_drawdown: 0.12,
                crash_duration_days: 5,
                recovery_days: 60,
                volatility_multiplier: 3.0,
                correlation_spike: true,
            },
            CrisisScenario::DotcomCrash2000 => ScenarioParams {
                peak_drawdown: 0.78, // NASDAQ dropped 78%
                crash_duration_days: 700,
                recovery_days: 2000,
                volatility_multiplier: 2.0,
                correlation_spike: false,
            },
            CrisisScenario::Custom {
                peak_drawdown,
                duration_days,
                recovery_days,
                volatility_multiplier,
                ..
            } => ScenarioParams {
                peak_drawdown: *peak_drawdown,
                crash_duration_days: *duration_days,
                recovery_days: *recovery_days,
                volatility_multiplier: *volatility_multiplier,
                correlation_spike: true,
            },
        }
    }
}

/// Scenario parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioParams {
    pub peak_drawdown: f64,
    pub crash_duration_days: u32,
    pub recovery_days: u32,
    pub volatility_multiplier: f64,
    pub correlation_spike: bool,
}

/// Stress test result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressTestResult {
    pub scenario: String,
    pub scenario_params: ScenarioParams,
    pub backtest_result: BacktestResult,

    // Stress-specific metrics
    pub peak_to_trough_drawdown: f64,
    pub max_daily_loss: f64,
    pub days_to_recovery: Option<u32>,
    pub survived: bool, // Strategy didn't go bankrupt
    pub margin_call_events: u32,

    // Risk metrics during crisis
    pub crisis_sharpe: f64,
    pub crisis_var_95: f64,
}

/// Generate synthetic crisis data
pub fn generate_crisis_candles(base_candles: &[Candle], scenario: &CrisisScenario) -> Vec<Candle> {
    let params = scenario.parameters();
    let mut result = base_candles.to_vec();

    if result.is_empty() {
        return result;
    }

    // Find a point to inject the crisis (around middle of data)
    let crisis_start = result.len() / 3;
    let crash_bars = params.crash_duration_days.min(result.len() as u32 / 4) as usize;
    let recovery_bars = params.recovery_days.min(result.len() as u32 / 4) as usize;

    if crisis_start + crash_bars + recovery_bars >= result.len() {
        return result; // Not enough data
    }

    // Get starting price
    let start_price: f64 = result[crisis_start]
        .close
        .to_string()
        .parse()
        .unwrap_or(100.0);
    let bottom_price = start_price * (1.0 - params.peak_drawdown);

    // Apply crash pattern
    for i in 0..crash_bars {
        let idx = crisis_start + i;
        if idx >= result.len() {
            break;
        }

        // Exponential decay during crash
        let progress = i as f64 / crash_bars as f64;
        let crash_factor = 1.0 - (params.peak_drawdown * progress.powf(0.7));
        let new_price = start_price * crash_factor;

        // Add volatility spike
        let vol_spike = params.volatility_multiplier;
        let high_low_range = (result[idx].high - result[idx].low)
            .to_string()
            .parse::<f64>()
            .unwrap_or(1.0)
            * vol_spike;

        result[idx].close = Decimal::from_f64_retain(new_price).unwrap_or(dec!(100));
        result[idx].open = Decimal::from_f64_retain(new_price * 1.02).unwrap_or(dec!(100));
        result[idx].high =
            Decimal::from_f64_retain(new_price + high_low_range / 2.0).unwrap_or(dec!(100));
        result[idx].low =
            Decimal::from_f64_retain(new_price - high_low_range / 2.0).unwrap_or(dec!(100));
    }

    // Apply recovery pattern
    for i in 0..recovery_bars {
        let idx = crisis_start + crash_bars + i;
        if idx >= result.len() {
            break;
        }

        // Logarithmic recovery
        let progress = i as f64 / recovery_bars as f64;
        let recovery_factor = params.peak_drawdown * (1.0 - (1.0 - progress).ln().exp() * 0.3);
        let new_price = bottom_price + (start_price - bottom_price) * progress.powf(1.5);

        result[idx].close = Decimal::from_f64_retain(new_price).unwrap_or(dec!(100));
        result[idx].open = result[idx].close;
        result[idx].high = result[idx].close + dec!(1);
        result[idx].low = result[idx].close - dec!(1);
    }

    result
}

/// Run stress test on strategy
pub fn run_stress_test<S: Strategy + Clone>(
    strategy: &S,
    base_candles: &[Candle],
    scenario: &CrisisScenario,
    backtest_config: &BacktestConfig,
) -> Result<StressTestResult, String> {
    // Generate crisis data
    let crisis_candles = generate_crisis_candles(base_candles, scenario);

    if crisis_candles.len() < 30 {
        return Err("Insufficient data for stress test".to_string());
    }

    // Run backtest on crisis data
    let engine = BacktestEngine::new(backtest_config.clone());
    let mut test_strategy = strategy.clone();
    let result = engine
        .run(&mut test_strategy, &crisis_candles)
        .map_err(|e| format!("Backtest failed: {:?}", e))?;

    // Calculate stress-specific metrics
    let equity_curve: Vec<f64> = result
        .equity_curve
        .iter()
        .map(|e| e.equity.to_string().parse().unwrap_or(0.0))
        .collect();

    // Peak to trough
    let mut peak = equity_curve[0];
    let mut max_dd = 0.0_f64;
    let mut trough_idx = 0;

    for (i, &eq) in equity_curve.iter().enumerate() {
        if eq > peak {
            peak = eq;
        }
        let dd = (peak - eq) / peak;
        if dd > max_dd {
            max_dd = dd;
            trough_idx = i;
        }
    }

    // Max daily loss
    let daily_returns: Vec<f64> = equity_curve
        .windows(2)
        .map(|w| {
            if w[0] > 0.0 {
                (w[1] - w[0]) / w[0]
            } else {
                0.0
            }
        })
        .collect();

    let max_daily_loss = daily_returns
        .iter()
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .copied()
        .unwrap_or(0.0)
        .abs();

    // Days to recovery from trough
    let days_to_recovery = equity_curve
        .iter()
        .skip(trough_idx)
        .position(|&eq| eq >= peak)
        .map(|d| d as u32);

    // Survived = final equity > 10% of initial
    let survived = equity_curve.last().unwrap_or(&0.0) > &(equity_curve[0] * 0.1);

    // Crisis Sharpe
    let mean: f64 = daily_returns.iter().sum::<f64>() / daily_returns.len().max(1) as f64;
    let variance: f64 = daily_returns
        .iter()
        .map(|r| (r - mean).powi(2))
        .sum::<f64>()
        / daily_returns.len().max(1) as f64;
    let std_dev = variance.sqrt();
    let crisis_sharpe = if std_dev > 1e-10 {
        (mean * 252.0_f64.sqrt()) / std_dev
    } else {
        0.0
    };

    // Crisis VaR
    let mut sorted_returns = daily_returns.clone();
    sorted_returns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let var_idx = (0.05 * sorted_returns.len() as f64) as usize;
    let crisis_var_95 = sorted_returns.get(var_idx).copied().unwrap_or(0.0).abs();

    Ok(StressTestResult {
        scenario: scenario.name().to_string(),
        scenario_params: scenario.parameters(),
        backtest_result: result,
        peak_to_trough_drawdown: max_dd * 100.0,
        max_daily_loss: max_daily_loss * 100.0,
        days_to_recovery,
        survived,
        margin_call_events: 0, // Would need margin tracking
        crisis_sharpe,
        crisis_var_95: crisis_var_95 * 100.0,
    })
}

/// Run all standard stress tests
pub fn run_all_stress_tests<S: Strategy + Clone>(
    strategy: &S,
    base_candles: &[Candle],
    backtest_config: &BacktestConfig,
) -> Vec<StressTestResult> {
    let scenarios = vec![
        CrisisScenario::FinancialCrisis2008,
        CrisisScenario::CovidCrash2020,
        CrisisScenario::FlashCrash2010,
        CrisisScenario::VolmageddonFeb2018,
    ];

    scenarios
        .iter()
        .filter_map(|scenario| {
            run_stress_test(strategy, base_candles, scenario, backtest_config).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scenario_params() {
        let scenario = CrisisScenario::FinancialCrisis2008;
        let params = scenario.parameters();
        assert!((params.peak_drawdown - 0.57).abs() < 0.01);
    }

    #[test]
    fn test_crisis_generation() {
        let base_time = Utc::now();
        let candles: Vec<Candle> = (0..200)
            .map(|i| Candle {
                symbol: common::types::asset::Symbol::stock("TEST"),
                open: dec!(100),
                high: dec!(102),
                low: dec!(98),
                close: dec!(100),
                volume: dec!(1000000),
                timestamp: base_time + chrono::Duration::days(i),
                interval_seconds: 86400,
            })
            .collect();

        let crisis = generate_crisis_candles(&candles, &CrisisScenario::CovidCrash2020);
        assert_eq!(crisis.len(), candles.len());

        // Check that there's a significant price drop
        let prices: Vec<f64> = crisis
            .iter()
            .map(|c| c.close.to_string().parse().unwrap_or(100.0))
            .collect();
        let min_price = prices.iter().cloned().fold(f64::INFINITY, f64::min);
        assert!(min_price < 90.0); // Should drop more than 10%
    }
}
