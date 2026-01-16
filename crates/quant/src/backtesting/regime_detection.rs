//! Market Regime Detection
//!
//! Classifies market conditions (Bull/Bear/High-Vol/Sideways)
//! using volatility and trend analysis. Essential for adaptive strategies.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::engine::BacktestResult;
use common::types::market::Candle;

/// Market regime classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarketRegime {
    /// Strong uptrend, low volatility
    Bull,
    /// Downtrend, moderate volatility
    Bear,
    /// High volatility, crisis mode
    HighVolatility,
    /// Range-bound, low volatility
    Sideways,
}

impl MarketRegime {
    pub fn as_str(&self) -> &'static str {
        match self {
            MarketRegime::Bull => "Bull",
            MarketRegime::Bear => "Bear",
            MarketRegime::HighVolatility => "High Volatility",
            MarketRegime::Sideways => "Sideways",
        }
    }
}

/// Regime detection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegimeConfig {
    /// Lookback period for trend detection
    pub trend_window: usize,
    /// Lookback period for volatility
    pub volatility_window: usize,
    /// Threshold for bull/bear classification (daily return %)
    pub trend_threshold: f64,
    /// Threshold for high volatility (annualized %)
    pub high_vol_threshold: f64,
}

impl Default for RegimeConfig {
    fn default() -> Self {
        Self {
            trend_window: 50,
            volatility_window: 20,
            trend_threshold: 0.0002,  // 0.02% daily = ~5% annual
            high_vol_threshold: 0.30, // 30% annualized vol
        }
    }
}

/// Regime detection over time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegimePoint {
    pub timestamp: DateTime<Utc>,
    pub regime: MarketRegime,
    pub trend_score: f64,
    pub volatility: f64,
}

/// Regime analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegimeAnalysis {
    pub regimes: Vec<RegimePoint>,
    pub regime_counts: HashMap<String, usize>,
    pub regime_percentages: HashMap<String, f64>,
    pub current_regime: MarketRegime,
    pub avg_duration_days: HashMap<String, f64>,
}

/// Backtest results segmented by regime
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegimeBacktestResult {
    pub regime: MarketRegime,
    pub num_bars: usize,
    pub total_return_pct: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown_pct: f64,
    pub num_trades: usize,
    pub win_rate: f64,
}

/// Detect current market regime from candle data
pub fn detect_regime(candles: &[Candle], config: &RegimeConfig) -> MarketRegime {
    if candles.len() < config.trend_window.max(config.volatility_window) {
        return MarketRegime::Sideways;
    }

    // Calculate returns
    let returns: Vec<f64> = candles
        .windows(2)
        .map(|w| {
            let prev: f64 = w[0].close.to_string().parse().unwrap_or(1.0);
            let curr: f64 = w[1].close.to_string().parse().unwrap_or(1.0);
            if prev > 0.0 {
                (curr - prev) / prev
            } else {
                0.0
            }
        })
        .collect();

    if returns.is_empty() {
        return MarketRegime::Sideways;
    }

    // Trend: average return over window
    let recent_returns: Vec<f64> = returns
        .iter()
        .rev()
        .take(config.trend_window.min(returns.len()))
        .copied()
        .collect();

    let trend = recent_returns.iter().sum::<f64>() / recent_returns.len() as f64;

    // Volatility: standard deviation of returns (annualized)
    let vol_returns: Vec<f64> = returns
        .iter()
        .rev()
        .take(config.volatility_window.min(returns.len()))
        .copied()
        .collect();

    let mean: f64 = vol_returns.iter().sum::<f64>() / vol_returns.len() as f64;
    let variance: f64 =
        vol_returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / vol_returns.len() as f64;

    let daily_vol = variance.sqrt();
    let annualized_vol = daily_vol * 252.0_f64.sqrt();

    // Classify regime
    if annualized_vol > config.high_vol_threshold {
        MarketRegime::HighVolatility
    } else if trend > config.trend_threshold {
        MarketRegime::Bull
    } else if trend < -config.trend_threshold {
        MarketRegime::Bear
    } else {
        MarketRegime::Sideways
    }
}

/// Analyze regimes over entire history
pub fn analyze_regimes(candles: &[Candle], config: &RegimeConfig) -> RegimeAnalysis {
    let min_window = config.trend_window.max(config.volatility_window);
    let mut regimes = Vec::new();
    let mut regime_counts: HashMap<String, usize> = HashMap::new();

    for i in min_window..candles.len() {
        let slice = &candles[..=i];
        let regime = detect_regime(slice, config);

        // Calculate metrics for logging
        let returns: Vec<f64> = slice
            .windows(2)
            .map(|w| {
                let prev: f64 = w[0].close.to_string().parse().unwrap_or(1.0);
                let curr: f64 = w[1].close.to_string().parse().unwrap_or(1.0);
                if prev > 0.0 {
                    (curr - prev) / prev
                } else {
                    0.0
                }
            })
            .collect();

        let recent: Vec<f64> = returns
            .iter()
            .rev()
            .take(config.trend_window)
            .copied()
            .collect();
        let trend_score = if recent.is_empty() {
            0.0
        } else {
            recent.iter().sum::<f64>() / recent.len() as f64
        };

        let vol_recent: Vec<f64> = returns
            .iter()
            .rev()
            .take(config.volatility_window)
            .copied()
            .collect();
        let mean: f64 = if vol_recent.is_empty() {
            0.0
        } else {
            vol_recent.iter().sum::<f64>() / vol_recent.len() as f64
        };
        let variance: f64 = if vol_recent.is_empty() {
            0.0
        } else {
            vol_recent.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / vol_recent.len() as f64
        };
        let volatility = variance.sqrt() * 252.0_f64.sqrt();

        regimes.push(RegimePoint {
            timestamp: candles[i].timestamp,
            regime,
            trend_score,
            volatility,
        });

        *regime_counts
            .entry(regime.as_str().to_string())
            .or_insert(0) += 1;
    }

    let total = regimes.len() as f64;
    let regime_percentages: HashMap<String, f64> = regime_counts
        .iter()
        .map(|(k, &v)| (k.clone(), v as f64 / total * 100.0))
        .collect();

    let current_regime = regimes
        .last()
        .map(|r| r.regime)
        .unwrap_or(MarketRegime::Sideways);

    // Calculate average duration (simplified)
    let avg_duration_days: HashMap<String, f64> = regime_counts
        .iter()
        .map(|(k, &v)| (k.clone(), if v > 0 { total / v as f64 } else { 0.0 }))
        .collect();

    RegimeAnalysis {
        regimes,
        regime_counts,
        regime_percentages,
        current_regime,
        avg_duration_days,
    }
}

/// Segment backtest results by market regime
pub fn segment_by_regime(
    equity_curve: &[(DateTime<Utc>, Decimal)],
    candles: &[Candle],
    config: &RegimeConfig,
) -> HashMap<MarketRegime, RegimeBacktestResult> {
    let regime_analysis = analyze_regimes(candles, config);
    let mut results: HashMap<MarketRegime, Vec<f64>> = HashMap::new();

    // Match equity points to regimes
    for (i, regime_point) in regime_analysis.regimes.iter().enumerate() {
        if i + 1 < equity_curve.len() {
            let prev: f64 = equity_curve[i].1.to_string().parse().unwrap_or(1.0);
            let curr: f64 = equity_curve[i + 1].1.to_string().parse().unwrap_or(1.0);
            let ret = if prev > 0.0 {
                (curr - prev) / prev
            } else {
                0.0
            };

            results.entry(regime_point.regime).or_default().push(ret);
        }
    }

    // Calculate metrics per regime
    results
        .into_iter()
        .map(|(regime, returns)| {
            let total_return = returns.iter().map(|r| 1.0 + r).product::<f64>() - 1.0;
            let mean = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance: f64 =
                returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / returns.len() as f64;
            let std_dev = variance.sqrt();

            let sharpe = if std_dev > 1e-10 {
                (mean * 252.0_f64.sqrt()) / std_dev
            } else {
                0.0
            };

            // Max drawdown calculation
            let mut peak = 1.0;
            let mut max_dd = 0.0;
            let mut equity = 1.0;
            for ret in &returns {
                equity *= 1.0 + ret;
                if equity > peak {
                    peak = equity;
                }
                let dd = (peak - equity) / peak;
                if dd > max_dd {
                    max_dd = dd;
                }
            }

            let win_rate =
                returns.iter().filter(|&&r| r > 0.0).count() as f64 / returns.len() as f64;

            (
                regime,
                RegimeBacktestResult {
                    regime,
                    num_bars: returns.len(),
                    total_return_pct: total_return * 100.0,
                    sharpe_ratio: sharpe,
                    max_drawdown_pct: max_dd * 100.0,
                    num_trades: 0, // Would need trade data
                    win_rate: win_rate * 100.0,
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regime_classification() {
        let config = RegimeConfig::default();

        // Create trending up data
        let base_time = Utc::now();
        let candles: Vec<Candle> = (0..100)
            .map(|i| Candle {
                symbol: common::types::asset::Symbol::stock("TEST"),
                open: dec!(100) + Decimal::from(i),
                high: dec!(102) + Decimal::from(i),
                low: dec!(99) + Decimal::from(i),
                close: dec!(101) + Decimal::from(i),
                volume: dec!(1000000),
                timestamp: base_time + chrono::Duration::days(i),
                interval_seconds: 86400,
            })
            .collect();

        let regime = detect_regime(&candles, &config);
        assert_eq!(regime, MarketRegime::Bull);
    }
}
