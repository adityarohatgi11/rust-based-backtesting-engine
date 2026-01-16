//! Multi-Asset Correlation Analysis
//!
//! Portfolio-level risk analysis including correlation matrices,
//! diversification benefit calculation, and portfolio VaR.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use common::types::market::Candle;

/// Correlation matrix for multiple assets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationMatrix {
    pub symbols: Vec<String>,
    pub matrix: Vec<Vec<f64>>,
    pub avg_correlation: f64,
    pub max_correlation: (String, String, f64),
    pub min_correlation: (String, String, f64),
}

/// Calculate returns from price series
pub fn calculate_returns(prices: &[f64]) -> Vec<f64> {
    prices
        .windows(2)
        .map(|w| {
            if w[0] > 0.0 {
                (w[1] - w[0]) / w[0]
            } else {
                0.0
            }
        })
        .collect()
}

/// Calculate correlation between two return series
pub fn calculate_correlation(returns_a: &[f64], returns_b: &[f64]) -> f64 {
    if returns_a.len() != returns_b.len() || returns_a.is_empty() {
        return 0.0;
    }

    let n = returns_a.len() as f64;
    let mean_a: f64 = returns_a.iter().sum::<f64>() / n;
    let mean_b: f64 = returns_b.iter().sum::<f64>() / n;

    let covariance: f64 = returns_a
        .iter()
        .zip(returns_b.iter())
        .map(|(a, b)| (a - mean_a) * (b - mean_b))
        .sum::<f64>()
        / n;

    let std_a: f64 = (returns_a.iter().map(|x| (x - mean_a).powi(2)).sum::<f64>() / n).sqrt();
    let std_b: f64 = (returns_b.iter().map(|x| (x - mean_b).powi(2)).sum::<f64>() / n).sqrt();

    if std_a < 1e-10 || std_b < 1e-10 {
        return 0.0;
    }

    covariance / (std_a * std_b)
}

/// Calculate rolling correlation
pub fn calculate_rolling_correlation(
    returns_a: &[f64],
    returns_b: &[f64],
    window: usize,
) -> Vec<f64> {
    if returns_a.len() != returns_b.len() || returns_a.len() < window {
        return Vec::new();
    }

    (0..=returns_a.len() - window)
        .map(|i| {
            let slice_a = &returns_a[i..i + window];
            let slice_b = &returns_b[i..i + window];
            calculate_correlation(slice_a, slice_b)
        })
        .collect()
}

/// Build correlation matrix from multiple asset candle data
pub fn build_correlation_matrix(assets: &[(String, Vec<Candle>)]) -> CorrelationMatrix {
    let n = assets.len();
    if n == 0 {
        return CorrelationMatrix {
            symbols: Vec::new(),
            matrix: Vec::new(),
            avg_correlation: 0.0,
            max_correlation: (String::new(), String::new(), 0.0),
            min_correlation: (String::new(), String::new(), 0.0),
        };
    }

    let symbols: Vec<String> = assets.iter().map(|(s, _)| s.clone()).collect();

    // Extract returns for each asset
    let all_returns: Vec<Vec<f64>> = assets
        .iter()
        .map(|(_, candles)| {
            let prices: Vec<f64> = candles
                .iter()
                .map(|c| c.close.to_string().parse().unwrap_or(0.0))
                .collect();
            calculate_returns(&prices)
        })
        .collect();

    // Build correlation matrix
    let mut matrix = vec![vec![0.0; n]; n];
    let mut correlations = Vec::new();
    let mut max_corr = (String::new(), String::new(), f64::NEG_INFINITY);
    let mut min_corr = (String::new(), String::new(), f64::INFINITY);

    for i in 0..n {
        for j in 0..n {
            if i == j {
                matrix[i][j] = 1.0;
            } else {
                let corr = calculate_correlation(&all_returns[i], &all_returns[j]);
                matrix[i][j] = corr;

                if i < j {
                    correlations.push(corr);
                    if corr > max_corr.2 {
                        max_corr = (symbols[i].clone(), symbols[j].clone(), corr);
                    }
                    if corr < min_corr.2 {
                        min_corr = (symbols[i].clone(), symbols[j].clone(), corr);
                    }
                }
            }
        }
    }

    let avg_correlation = if correlations.is_empty() {
        0.0
    } else {
        correlations.iter().sum::<f64>() / correlations.len() as f64
    };

    CorrelationMatrix {
        symbols,
        matrix,
        avg_correlation,
        max_correlation: max_corr,
        min_correlation: min_corr,
    }
}

/// Calculate portfolio variance given weights and covariance matrix
pub fn calculate_portfolio_variance(weights: &[f64], returns_matrix: &[Vec<f64>]) -> f64 {
    if weights.len() != returns_matrix.len() || weights.is_empty() {
        return 0.0;
    }

    let n = weights.len();
    let num_returns = returns_matrix[0].len();

    // Build covariance matrix
    let means: Vec<f64> = returns_matrix
        .iter()
        .map(|ret| ret.iter().sum::<f64>() / num_returns as f64)
        .collect();

    let mut cov_matrix = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let cov: f64 = returns_matrix[i]
                .iter()
                .zip(returns_matrix[j].iter())
                .map(|(a, b)| (a - means[i]) * (b - means[j]))
                .sum::<f64>()
                / num_returns as f64;
            cov_matrix[i][j] = cov;
        }
    }

    // Portfolio variance = w' * Cov * w
    let mut variance = 0.0;
    for i in 0..n {
        for j in 0..n {
            variance += weights[i] * weights[j] * cov_matrix[i][j];
        }
    }

    variance
}

/// Calculate portfolio VaR using variance-covariance method
pub fn calculate_portfolio_var(
    weights: &[f64],
    returns_matrix: &[Vec<f64>],
    confidence: f64,
    portfolio_value: f64,
) -> f64 {
    let variance = calculate_portfolio_variance(weights, returns_matrix);
    let std_dev = variance.sqrt();

    // Z-score for confidence level
    let z_score = match (confidence * 100.0) as u32 {
        95 => 1.645,
        99 => 2.326,
        _ => 1.645,
    };

    // Daily VaR
    let daily_var = z_score * std_dev * portfolio_value;
    daily_var
}

/// Calculate diversification benefit
///
/// Measures how much risk is reduced through diversification
pub fn calculate_diversification_benefit(
    weights: &[f64],
    individual_volatilities: &[f64],
    portfolio_volatility: f64,
) -> f64 {
    if weights.len() != individual_volatilities.len() || weights.is_empty() {
        return 0.0;
    }

    // Weighted sum of individual volatilities
    let undiversified_vol: f64 = weights
        .iter()
        .zip(individual_volatilities.iter())
        .map(|(w, v)| w * v)
        .sum();

    if undiversified_vol < 1e-10 {
        return 0.0;
    }

    // Diversification benefit = 1 - (portfolio vol / undiversified vol)
    1.0 - (portfolio_volatility / undiversified_vol)
}

/// Optimal portfolio weights using mean-variance optimization (simplified)
pub fn calculate_minimum_variance_weights(returns_matrix: &[Vec<f64>]) -> Vec<f64> {
    let n = returns_matrix.len();
    if n == 0 {
        return Vec::new();
    }

    // For simplicity, return equal weights
    // A full implementation would use quadratic programming
    vec![1.0 / n as f64; n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correlation_same_series() {
        let returns = vec![0.01, -0.02, 0.015, -0.01, 0.005];
        let corr = calculate_correlation(&returns, &returns);
        assert!((corr - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_correlation_inverse() {
        let returns_a = vec![0.01, 0.02, 0.03, 0.04, 0.05];
        let returns_b = vec![-0.01, -0.02, -0.03, -0.04, -0.05];
        let corr = calculate_correlation(&returns_a, &returns_b);
        assert!((corr - (-1.0)).abs() < 0.001);
    }

    #[test]
    fn test_portfolio_variance() {
        let weights = vec![0.5, 0.5];
        let returns = vec![
            vec![0.01, 0.02, -0.01, 0.015],
            vec![0.01, 0.02, -0.01, 0.015],
        ];
        let variance = calculate_portfolio_variance(&weights, &returns);
        assert!(variance > 0.0);
    }
}
