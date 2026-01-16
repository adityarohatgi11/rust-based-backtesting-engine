//! Monte Carlo Simulation Engine
//!
//! Tests strategy robustness through randomized simulations.
//! Critical for validating that results aren't due to luck.

use rand::prelude::*;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::engine::{BacktestConfig, BacktestEngine, BacktestResult, Strategy};
use common::types::market::Candle;

/// Monte Carlo configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonteCarloConfig {
    /// Number of simulation runs
    pub num_simulations: usize,
    /// Shuffle trade order (for path dependency)
    pub shuffle_trades: bool,
    /// Parameter perturbation percentage (±X%)
    pub parameter_noise: f64,
    /// Use block bootstrap instead of IID
    pub block_bootstrap: Option<usize>,
    /// Random seed for reproducibility
    pub seed: Option<u64>,
}

impl Default for MonteCarloConfig {
    fn default() -> Self {
        Self {
            num_simulations: 1000,
            shuffle_trades: true,
            parameter_noise: 0.10,     // ±10%
            block_bootstrap: Some(20), // 20-day blocks
            seed: None,
        }
    }
}

/// Distribution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributionStats {
    pub mean: f64,
    pub std_dev: f64,
    pub percentile_5: f64,
    pub percentile_25: f64,
    pub percentile_50: f64,
    pub percentile_75: f64,
    pub percentile_95: f64,
    pub min: f64,
    pub max: f64,
}

impl DistributionStats {
    pub fn from_samples(samples: &[f64]) -> Self {
        if samples.is_empty() {
            return Self::default();
        }

        let mut sorted = samples.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let n = sorted.len();
        let mean = sorted.iter().sum::<f64>() / n as f64;
        let variance = sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;

        // Use proper percentile indexing (0-indexed, so subtract 1 from percentage-based index)
        let percentile_idx = |p: f64| ((p * (n - 1) as f64).round() as usize).min(n - 1);

        Self {
            mean,
            std_dev: variance.sqrt(),
            percentile_5: sorted[percentile_idx(0.05)],
            percentile_25: sorted[percentile_idx(0.25)],
            percentile_50: sorted[percentile_idx(0.50)],
            percentile_75: sorted[percentile_idx(0.75)],
            percentile_95: sorted[percentile_idx(0.95)],
            min: sorted[0],
            max: sorted[n - 1],
        }
    }
}

impl Default for DistributionStats {
    fn default() -> Self {
        Self {
            mean: 0.0,
            std_dev: 0.0,
            percentile_5: 0.0,
            percentile_25: 0.0,
            percentile_50: 0.0,
            percentile_75: 0.0,
            percentile_95: 0.0,
            min: 0.0,
            max: 0.0,
        }
    }
}

/// Monte Carlo simulation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonteCarloResult {
    pub strategy_name: String,
    pub config: MonteCarloConfig,
    pub num_simulations_run: usize,

    // Distribution of key metrics
    pub return_distribution: DistributionStats,
    pub sharpe_distribution: DistributionStats,
    pub drawdown_distribution: DistributionStats,
    pub win_rate_distribution: DistributionStats,

    // Risk metrics
    pub probability_of_loss: f64,
    pub probability_of_ruin: f64,  // P(drawdown > 50%)
    pub expected_shortfall_5: f64, // Average of worst 5%

    // Confidence intervals
    pub return_ci_95: (f64, f64),
    pub sharpe_ci_95: (f64, f64),

    // Individual simulation results (for plotting)
    pub simulation_returns: Vec<f64>,
    pub simulation_sharpes: Vec<f64>,
}

/// Monte Carlo simulation engine
pub struct MonteCarloEngine {
    backtest_config: BacktestConfig,
    mc_config: MonteCarloConfig,
}

impl MonteCarloEngine {
    pub fn new(backtest_config: BacktestConfig, mc_config: MonteCarloConfig) -> Self {
        Self {
            backtest_config,
            mc_config,
        }
    }

    /// Block bootstrap resampling
    fn block_bootstrap(&self, candles: &[Candle], rng: &mut impl Rng) -> Vec<Candle> {
        let block_size = self.mc_config.block_bootstrap.unwrap_or(20);
        let num_blocks = (candles.len() + block_size - 1) / block_size;

        let mut result = Vec::with_capacity(candles.len());
        let mut base_time = candles
            .first()
            .map(|c| c.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        for _ in 0..num_blocks {
            let block_start = rng.gen_range(0..candles.len().saturating_sub(block_size).max(1));
            let block_end = (block_start + block_size).min(candles.len());

            for candle in &candles[block_start..block_end] {
                let mut new_candle = candle.clone();
                new_candle.timestamp = base_time;
                base_time = base_time + chrono::Duration::days(1);
                result.push(new_candle);
            }
        }

        result.truncate(candles.len());
        result
    }

    /// Simple shuffle resampling
    fn shuffle_resample(&self, candles: &[Candle], rng: &mut impl Rng) -> Vec<Candle> {
        let mut indices: Vec<usize> = (0..candles.len()).collect();
        indices.shuffle(rng);

        let base_time = candles
            .first()
            .map(|c| c.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        indices
            .iter()
            .enumerate()
            .map(|(i, &idx)| {
                let mut candle = candles[idx].clone();
                candle.timestamp = base_time + chrono::Duration::days(i as i64);
                candle
            })
            .collect()
    }

    /// Run Monte Carlo simulation
    pub fn run<S: Strategy + Clone>(
        &self,
        strategy: &S,
        candles: &[Candle],
    ) -> Result<MonteCarloResult, String> {
        if candles.len() < 50 {
            return Err("Insufficient data for Monte Carlo simulation".to_string());
        }

        let mut rng: StdRng = match self.mc_config.seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };

        let engine = BacktestEngine::new(self.backtest_config.clone());

        let mut simulation_returns = Vec::with_capacity(self.mc_config.num_simulations);
        let mut simulation_sharpes = Vec::with_capacity(self.mc_config.num_simulations);
        let mut simulation_drawdowns = Vec::with_capacity(self.mc_config.num_simulations);
        let mut simulation_win_rates = Vec::with_capacity(self.mc_config.num_simulations);

        for _ in 0..self.mc_config.num_simulations {
            // Resample data
            let resampled = if self.mc_config.block_bootstrap.is_some() {
                self.block_bootstrap(candles, &mut rng)
            } else if self.mc_config.shuffle_trades {
                self.shuffle_resample(candles, &mut rng)
            } else {
                candles.to_vec()
            };

            // Run backtest
            let mut sim_strategy = strategy.clone();
            match engine.run(&mut sim_strategy, &resampled) {
                Ok(result) => {
                    let ret: f64 = result.total_return_pct.to_string().parse().unwrap_or(0.0);
                    let dd: f64 = result.max_drawdown_pct.to_string().parse().unwrap_or(0.0);

                    simulation_returns.push(ret);
                    simulation_sharpes.push(result.sharpe_ratio);
                    simulation_drawdowns.push(dd);
                    simulation_win_rates.push(result.win_rate * 100.0);
                }
                Err(_) => continue, // Skip failed simulations
            }
        }

        if simulation_returns.is_empty() {
            return Err("All simulations failed".to_string());
        }

        let num_simulations_run = simulation_returns.len();

        // Calculate distributions
        let return_distribution = DistributionStats::from_samples(&simulation_returns);
        let sharpe_distribution = DistributionStats::from_samples(&simulation_sharpes);
        let drawdown_distribution = DistributionStats::from_samples(&simulation_drawdowns);
        let win_rate_distribution = DistributionStats::from_samples(&simulation_win_rates);

        // Risk metrics
        let losing_sims = simulation_returns.iter().filter(|&&r| r < 0.0).count();
        let probability_of_loss = losing_sims as f64 / num_simulations_run as f64;

        let ruined_sims = simulation_drawdowns.iter().filter(|&&dd| dd > 50.0).count();
        let probability_of_ruin = ruined_sims as f64 / num_simulations_run as f64;

        // Expected shortfall (worst 5%)
        let mut sorted_returns = simulation_returns.clone();
        sorted_returns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let worst_5_pct = (num_simulations_run as f64 * 0.05) as usize;
        let expected_shortfall_5 = if worst_5_pct > 0 {
            sorted_returns.iter().take(worst_5_pct).sum::<f64>() / worst_5_pct as f64
        } else {
            sorted_returns.first().copied().unwrap_or(0.0)
        };

        // 95% confidence intervals
        let return_ci_95 = (
            return_distribution.percentile_5,
            return_distribution.percentile_95,
        );
        let sharpe_ci_95 = (
            sharpe_distribution.percentile_5,
            sharpe_distribution.percentile_95,
        );

        Ok(MonteCarloResult {
            strategy_name: strategy.name().to_string(),
            config: self.mc_config.clone(),
            num_simulations_run,
            return_distribution,
            sharpe_distribution,
            drawdown_distribution,
            win_rate_distribution,
            probability_of_loss,
            probability_of_ruin,
            expected_shortfall_5,
            return_ci_95,
            sharpe_ci_95,
            simulation_returns,
            simulation_sharpes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distribution_stats() {
        let samples: Vec<f64> = (1..=100).map(|i| i as f64).collect();
        let stats = DistributionStats::from_samples(&samples);

        assert!((stats.mean - 50.5).abs() < 0.1);
        // For 100 samples from 1-100, median is between 50 and 51 depending on method
        assert!(
            (stats.percentile_50 - 50.5).abs() < 1.5,
            "Median should be ~50.5, got {}",
            stats.percentile_50
        );
    }

    #[test]
    fn test_mc_config_default() {
        let config = MonteCarloConfig::default();
        assert_eq!(config.num_simulations, 1000);
        assert!(config.shuffle_trades);
    }
}
