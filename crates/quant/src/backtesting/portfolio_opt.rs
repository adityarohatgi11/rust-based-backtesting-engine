//! Portfolio Optimization
//!
//! Mean-variance, risk parity, and hierarchical risk parity optimization.

use serde::{Deserialize, Serialize};

/// Portfolio optimization method
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OptimizationMethod {
    MeanVariance { target_return: Option<f64> },
    MinimumVariance,
    RiskParity,
    HierarchicalRiskParity,
    MaxSharpe,
    EqualWeight,
}

/// Portfolio optimization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioConfig {
    pub method: OptimizationMethod,
    pub risk_free_rate: f64,
    pub max_weight: f64, // Maximum weight per asset
    pub min_weight: f64, // Minimum weight per asset
    pub allow_short: bool,
}

impl Default for PortfolioConfig {
    fn default() -> Self {
        Self {
            method: OptimizationMethod::MinimumVariance,
            risk_free_rate: 0.05,
            max_weight: 0.30,
            min_weight: 0.0,
            allow_short: false,
        }
    }
}

/// Portfolio optimization result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationResult {
    pub weights: Vec<f64>,
    pub asset_names: Vec<String>,
    pub expected_return: f64,
    pub portfolio_volatility: f64,
    pub sharpe_ratio: f64,
    pub diversification_ratio: f64,
}

/// Calculate covariance matrix from returns
pub fn calculate_covariance_matrix(returns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n_assets = returns.len();
    if n_assets == 0 {
        return vec![];
    }

    let n_periods = returns[0].len();
    if n_periods == 0 {
        return vec![vec![0.0; n_assets]; n_assets];
    }

    // Calculate means
    let means: Vec<f64> = returns
        .iter()
        .map(|r| r.iter().sum::<f64>() / n_periods as f64)
        .collect();

    // Calculate covariance matrix
    let mut cov_matrix = vec![vec![0.0; n_assets]; n_assets];

    for i in 0..n_assets {
        for j in 0..n_assets {
            let cov: f64 = (0..n_periods)
                .map(|t| (returns[i][t] - means[i]) * (returns[j][t] - means[j]))
                .sum::<f64>()
                / (n_periods - 1) as f64;
            cov_matrix[i][j] = cov;
        }
    }

    cov_matrix
}

/// Equal weight portfolio
pub fn equal_weight_portfolio(n_assets: usize) -> Vec<f64> {
    vec![1.0 / n_assets as f64; n_assets]
}

/// Minimum variance portfolio (simplified)
pub fn minimum_variance_portfolio(cov_matrix: &[Vec<f64>]) -> Vec<f64> {
    let n = cov_matrix.len();
    if n == 0 {
        return vec![];
    }

    // Inverse-variance weighting as approximation
    let variances: Vec<f64> = (0..n).map(|i| cov_matrix[i][i]).collect();
    let inv_variances: Vec<f64> = variances
        .iter()
        .map(|v| if *v > 0.0 { 1.0 / v } else { 0.0 })
        .collect();
    let total: f64 = inv_variances.iter().sum();

    if total == 0.0 {
        return equal_weight_portfolio(n);
    }

    inv_variances.iter().map(|w| w / total).collect()
}

/// Risk parity portfolio - equal risk contribution
pub fn risk_parity_portfolio(cov_matrix: &[Vec<f64>]) -> Vec<f64> {
    let n = cov_matrix.len();
    if n == 0 {
        return vec![];
    }

    // Volatility-inverse weighting as approximation
    let volatilities: Vec<f64> = (0..n).map(|i| cov_matrix[i][i].sqrt()).collect();
    let inv_vols: Vec<f64> = volatilities
        .iter()
        .map(|v| if *v > 0.0 { 1.0 / v } else { 0.0 })
        .collect();
    let total: f64 = inv_vols.iter().sum();

    if total == 0.0 {
        return equal_weight_portfolio(n);
    }

    inv_vols.iter().map(|w| w / total).collect()
}

/// Maximum Sharpe ratio portfolio (simplified)
pub fn max_sharpe_portfolio(
    expected_returns: &[f64],
    cov_matrix: &[Vec<f64>],
    risk_free_rate: f64,
) -> Vec<f64> {
    let n = cov_matrix.len();
    if n == 0 || expected_returns.len() != n {
        return vec![];
    }

    // Excess returns
    let excess: Vec<f64> = expected_returns
        .iter()
        .map(|r| r - risk_free_rate)
        .collect();

    // Use Sharpe ratio weighting
    let volatilities: Vec<f64> = (0..n).map(|i| cov_matrix[i][i].sqrt()).collect();
    let sharpe_weights: Vec<f64> = excess
        .iter()
        .zip(volatilities.iter())
        .map(|(e, v)| if *v > 0.0 { (*e / v).max(0.0) } else { 0.0 })
        .collect();

    let total: f64 = sharpe_weights.iter().sum();
    if total == 0.0 {
        return equal_weight_portfolio(n);
    }

    sharpe_weights.iter().map(|w| w / total).collect()
}

/// Hierarchical Risk Parity (HRP) - Lopez de Prado's approach
pub fn hierarchical_risk_parity(returns: &[Vec<f64>], asset_names: &[String]) -> Vec<f64> {
    let n = returns.len();
    if n == 0 {
        return vec![];
    }

    // Step 1: Calculate correlation matrix
    let cov_matrix = calculate_covariance_matrix(returns);
    let volatilities: Vec<f64> = (0..n).map(|i| cov_matrix[i][i].sqrt()).collect();

    // Step 2: Distance matrix from correlations
    let mut distances = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i != j && volatilities[i] > 0.0 && volatilities[j] > 0.0 {
                let corr = cov_matrix[i][j] / (volatilities[i] * volatilities[j]);
                distances[i][j] = ((1.0 - corr) / 2.0).sqrt();
            }
        }
    }

    // Step 3: Hierarchical clustering (simplified single-linkage)
    let clusters = simple_hierarchical_clustering(&distances);

    // Step 4: Quasi-diagonalization and inverse-variance allocation
    let mut weights = vec![1.0; n];

    // Apply inverse-variance within clusters
    for cluster in &clusters {
        if cluster.len() > 1 {
            let cluster_vols: Vec<f64> = cluster.iter().map(|&i| volatilities[i]).collect();
            let total_inv_vol: f64 = cluster_vols
                .iter()
                .map(|v| if *v > 0.0 { 1.0 / v } else { 0.0 })
                .sum();

            if total_inv_vol > 0.0 {
                for (idx, &asset_idx) in cluster.iter().enumerate() {
                    let vol = cluster_vols[idx];
                    weights[asset_idx] = if vol > 0.0 {
                        (1.0 / vol) / total_inv_vol
                    } else {
                        0.0
                    };
                }
            }
        }
    }

    // Normalize
    let total: f64 = weights.iter().sum();
    if total > 0.0 {
        weights.iter_mut().for_each(|w| *w /= total);
    }

    weights
}

/// Simple hierarchical clustering
fn simple_hierarchical_clustering(distances: &[Vec<f64>]) -> Vec<Vec<usize>> {
    let n = distances.len();
    if n <= 2 {
        return (0..n).map(|i| vec![i]).collect();
    }

    // Create initial clusters
    let mut clusters: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();

    // Simple threshold-based clustering
    let threshold = 0.5;

    let mut merged = vec![false; n];
    for i in 0..n {
        if merged[i] {
            continue;
        }
        for j in (i + 1)..n {
            if merged[j] {
                continue;
            }
            if distances[i][j] < threshold {
                clusters[i].push(j);
                merged[j] = true;
            }
        }
    }

    clusters.retain(|c| !c.is_empty());
    clusters
}

/// Run portfolio optimization
pub fn optimize_portfolio(
    returns: &[Vec<f64>],
    asset_names: &[String],
    config: &PortfolioConfig,
) -> OptimizationResult {
    let n = returns.len();
    if n == 0 {
        return OptimizationResult::default();
    }

    let cov_matrix = calculate_covariance_matrix(returns);
    let expected_returns: Vec<f64> = returns
        .iter()
        .map(|r| r.iter().sum::<f64>() / r.len() as f64 * 252.0)
        .collect();

    let weights = match &config.method {
        OptimizationMethod::EqualWeight => equal_weight_portfolio(n),
        OptimizationMethod::MinimumVariance => minimum_variance_portfolio(&cov_matrix),
        OptimizationMethod::RiskParity => risk_parity_portfolio(&cov_matrix),
        OptimizationMethod::MaxSharpe => {
            max_sharpe_portfolio(&expected_returns, &cov_matrix, config.risk_free_rate)
        }
        OptimizationMethod::HierarchicalRiskParity => {
            hierarchical_risk_parity(returns, asset_names)
        }
        OptimizationMethod::MeanVariance { target_return: _ } => {
            minimum_variance_portfolio(&cov_matrix)
        }
    };

    // Apply constraints
    let mut constrained = apply_weight_constraints(&weights, config);

    // Calculate portfolio metrics
    let port_return = constrained
        .iter()
        .zip(expected_returns.iter())
        .map(|(w, r)| w * r)
        .sum();
    let port_variance = calculate_portfolio_variance(&constrained, &cov_matrix);
    let port_vol = port_variance.sqrt();
    let sharpe = if port_vol > 0.0 {
        (port_return - config.risk_free_rate) / port_vol
    } else {
        0.0
    };

    // Diversification ratio
    let weighted_vol: f64 = constrained
        .iter()
        .zip((0..n).map(|i| cov_matrix[i][i].sqrt()))
        .map(|(w, v)| w * v)
        .sum();
    let div_ratio = if port_vol > 0.0 {
        weighted_vol / port_vol
    } else {
        1.0
    };

    OptimizationResult {
        weights: constrained,
        asset_names: asset_names.to_vec(),
        expected_return: port_return,
        portfolio_volatility: port_vol,
        sharpe_ratio: sharpe,
        diversification_ratio: div_ratio,
    }
}

fn apply_weight_constraints(weights: &[f64], config: &PortfolioConfig) -> Vec<f64> {
    let mut constrained: Vec<f64> = weights
        .iter()
        .map(|w| {
            let w = if !config.allow_short {
                w.max(config.min_weight)
            } else {
                *w
            };
            w.min(config.max_weight)
        })
        .collect();

    // Renormalize
    let total: f64 = constrained.iter().sum();
    if total > 0.0 {
        constrained.iter_mut().for_each(|w| *w /= total);
    }

    constrained
}

fn calculate_portfolio_variance(weights: &[f64], cov_matrix: &[Vec<f64>]) -> f64 {
    let n = weights.len();
    let mut variance = 0.0;

    for i in 0..n {
        for j in 0..n {
            variance += weights[i] * weights[j] * cov_matrix[i][j];
        }
    }

    variance * 252.0 // Annualized
}

impl Default for OptimizationResult {
    fn default() -> Self {
        Self {
            weights: vec![],
            asset_names: vec![],
            expected_return: 0.0,
            portfolio_volatility: 0.0,
            sharpe_ratio: 0.0,
            diversification_ratio: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equal_weight() {
        let weights = equal_weight_portfolio(4);
        assert_eq!(weights.len(), 4);
        assert!((weights.iter().sum::<f64>() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_covariance_matrix() {
        let returns = vec![
            vec![0.01, 0.02, -0.01, 0.015],
            vec![0.02, 0.01, -0.005, 0.01],
        ];
        let cov = calculate_covariance_matrix(&returns);
        assert_eq!(cov.len(), 2);
        assert_eq!(cov[0].len(), 2);
    }
}
