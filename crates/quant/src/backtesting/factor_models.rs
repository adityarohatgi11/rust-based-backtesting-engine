//! Factor Models for Quantitative Analysis
//!
//! Implementation of multi-factor models used by institutional investors
//! to decompose returns into systematic risk factors.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Factor exposure for an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorExposure {
    pub market_beta: f64,       // Exposure to market returns
    pub size_factor: f64,       // SMB (Small Minus Big)
    pub value_factor: f64,      // HML (High Minus Low book-to-market)
    pub momentum_factor: f64,   // WML (Winners Minus Losers)
    pub quality_factor: f64,    // Profitability factor
    pub volatility_factor: f64, // Low-vol premium
}

/// Factor model regression results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorModelResult {
    pub alpha: f64, // Jensen's alpha (unexplained return)
    pub exposures: FactorExposure,
    pub r_squared: f64,           // Model fit
    pub residual_volatility: f64, // Idiosyncratic risk
    pub factor_contributions: FactorContributions,
}

/// Contribution of each factor to total return
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorContributions {
    pub market: f64,
    pub size: f64,
    pub value: f64,
    pub momentum: f64,
    pub quality: f64,
    pub alpha: f64, // Unexplained
}

/// Calculate market beta using regression
pub fn calculate_beta(asset_returns: &[f64], market_returns: &[f64]) -> f64 {
    if asset_returns.len() != market_returns.len() || asset_returns.len() < 2 {
        return 1.0;
    }

    let n = asset_returns.len() as f64;
    let mean_asset: f64 = asset_returns.iter().sum::<f64>() / n;
    let mean_market: f64 = market_returns.iter().sum::<f64>() / n;

    let covariance: f64 = asset_returns
        .iter()
        .zip(market_returns.iter())
        .map(|(a, m)| (a - mean_asset) * (m - mean_market))
        .sum::<f64>()
        / n;

    let market_variance: f64 = market_returns
        .iter()
        .map(|m| (m - mean_market).powi(2))
        .sum::<f64>()
        / n;

    if market_variance.abs() < 1e-10 {
        return 1.0;
    }

    covariance / market_variance
}

/// Calculate momentum factor (12-1 month returns)
pub fn calculate_momentum_factor(prices: &[f64]) -> f64 {
    if prices.len() < 252 {
        return 0.0;
    }

    // 12-month return minus 1-month return
    let start_idx = prices.len().saturating_sub(252);
    let end_idx = prices.len().saturating_sub(21);

    if start_idx >= end_idx || start_idx >= prices.len() || end_idx >= prices.len() {
        return 0.0;
    }

    let momentum_return = (prices[end_idx] - prices[start_idx]) / prices[start_idx];
    momentum_return
}

/// Calculate volatility factor (realized vol / historical vol)
pub fn calculate_volatility_factor(returns: &[f64], lookback: usize) -> f64 {
    if returns.len() < lookback {
        return 1.0;
    }

    let recent = &returns[returns.len() - lookback..];
    let mean: f64 = recent.iter().sum::<f64>() / lookback as f64;
    let variance: f64 = recent.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / lookback as f64;

    // Annualized volatility
    variance.sqrt() * (252.0_f64).sqrt()
}

/// Run multi-factor regression to decompose returns
pub fn run_factor_model(
    asset_returns: &[f64],
    market_returns: &[f64],
    size_factor: &[f64],     // SMB returns
    value_factor: &[f64],    // HML returns
    momentum_factor: &[f64], // WML returns
) -> FactorModelResult {
    let n = asset_returns.len();
    if n < 30 {
        return FactorModelResult::default();
    }

    // Simple OLS regression for beta
    let market_beta = calculate_beta(asset_returns, market_returns);
    let size_beta = calculate_beta(asset_returns, size_factor);
    let value_beta = calculate_beta(asset_returns, value_factor);
    let momentum_beta = calculate_beta(asset_returns, momentum_factor);

    // Calculate alpha (average excess return unexplained by factors)
    let mean_asset: f64 = asset_returns.iter().sum::<f64>() / n as f64;
    let mean_market: f64 = market_returns.iter().sum::<f64>() / n as f64;
    let mean_size: f64 = size_factor.iter().sum::<f64>() / n as f64;
    let mean_value: f64 = value_factor.iter().sum::<f64>() / n as f64;
    let mean_momentum: f64 = momentum_factor.iter().sum::<f64>() / n as f64;

    let alpha = mean_asset
        - market_beta * mean_market
        - size_beta * mean_size
        - value_beta * mean_value
        - momentum_beta * mean_momentum;

    // Calculate R-squared
    let mut ss_res = 0.0;
    let mut ss_tot = 0.0;
    for i in 0..n {
        let predicted = alpha
            + market_beta * market_returns[i]
            + size_beta * size_factor[i]
            + value_beta * value_factor[i]
            + momentum_beta * momentum_factor[i];
        ss_res += (asset_returns[i] - predicted).powi(2);
        ss_tot += (asset_returns[i] - mean_asset).powi(2);
    }
    let r_squared = if ss_tot > 0.0 {
        1.0 - (ss_res / ss_tot)
    } else {
        0.0
    };

    // Residual volatility
    let residual_vol = (ss_res / n as f64).sqrt() * (252.0_f64).sqrt();

    // Factor contributions
    let total_return = mean_asset * 252.0; // Annualized
    let market_contrib = market_beta * mean_market * 252.0;
    let size_contrib = size_beta * mean_size * 252.0;
    let value_contrib = value_beta * mean_value * 252.0;
    let momentum_contrib = momentum_beta * mean_momentum * 252.0;
    let alpha_contrib = alpha * 252.0;

    FactorModelResult {
        alpha: alpha * 252.0, // Annualized
        exposures: FactorExposure {
            market_beta,
            size_factor: size_beta,
            value_factor: value_beta,
            momentum_factor: momentum_beta,
            quality_factor: 0.0, // Would need quality data
            volatility_factor: 0.0,
        },
        r_squared,
        residual_volatility: residual_vol,
        factor_contributions: FactorContributions {
            market: market_contrib,
            size: size_contrib,
            value: value_contrib,
            momentum: momentum_contrib,
            quality: 0.0,
            alpha: alpha_contrib,
        },
    }
}

/// Synthetic factor generation from price data
/// (When actual factor data isn't available)
pub fn generate_synthetic_factors(prices: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = prices.len();
    if n < 50 {
        return (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    }

    let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();

    // Size factor: simulated based on market conditions
    let size_factor: Vec<f64> = returns
        .iter()
        .enumerate()
        .map(|(i, r)| {
            // Small caps outperform when market is recovering (positive returns after drawdown)
            let lookback = 20.min(i + 1);
            let recent_vol: f64 = returns[i.saturating_sub(lookback)..=i]
                .iter()
                .map(|x| x.powi(2))
                .sum::<f64>()
                / lookback as f64;
            0.002 * (1.0 - recent_vol.sqrt() * 5.0) // ~2% annual premium, reduced in high vol
        })
        .collect();

    // Value factor: mean reversion signal
    let value_factor: Vec<f64> = (0..returns.len())
        .map(|i| {
            let lookback = 60.min(i + 1);
            let cum_ret: f64 = returns[i.saturating_sub(lookback)..=i].iter().sum();
            -0.001 * cum_ret.signum() // Value outperforms after large moves
        })
        .collect();

    // Momentum factor: trend following
    let momentum_factor: Vec<f64> = (0..returns.len())
        .map(|i| {
            let lookback = 120.min(i + 1);
            let start = i.saturating_sub(lookback);
            let trend: f64 = returns[start..=i.saturating_sub(20.min(i))].iter().sum();
            0.001 * trend.signum() // Follow the trend
        })
        .collect();

    (size_factor, value_factor, momentum_factor)
}

impl Default for FactorModelResult {
    fn default() -> Self {
        Self {
            alpha: 0.0,
            exposures: FactorExposure {
                market_beta: 1.0,
                size_factor: 0.0,
                value_factor: 0.0,
                momentum_factor: 0.0,
                quality_factor: 0.0,
                volatility_factor: 0.0,
            },
            r_squared: 0.0,
            residual_volatility: 0.0,
            factor_contributions: FactorContributions {
                market: 0.0,
                size: 0.0,
                value: 0.0,
                momentum: 0.0,
                quality: 0.0,
                alpha: 0.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_beta_calculation() {
        let asset = vec![0.01, 0.02, -0.01, 0.015, 0.005];
        let market = vec![0.01, 0.015, -0.005, 0.01, 0.003];
        let beta = calculate_beta(&asset, &market);
        assert!(beta > 0.5 && beta < 2.0);
    }

    #[test]
    fn test_momentum_factor() {
        let prices: Vec<f64> = (0..300).map(|i| 100.0 + i as f64 * 0.1).collect();
        let momentum = calculate_momentum_factor(&prices);
        assert!(momentum > 0.0); // Uptrending
    }
}
