//! Advanced Risk Metrics for Institutional Backtesting
//!
//! Implements hedge fund-grade risk metrics including VaR, CVaR,
//! Calmar Ratio, Information Ratio, and factor decomposition.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

/// Comprehensive risk metrics result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskMetrics {
    // Value at Risk
    pub var_95: f64,
    pub var_99: f64,

    // Conditional VaR (Expected Shortfall)
    pub cvar_95: f64,
    pub cvar_99: f64,

    // Return-based ratios
    pub calmar_ratio: f64,
    pub information_ratio: Option<f64>,
    pub treynor_ratio: Option<f64>,
    pub omega_ratio: f64,

    // CAPM metrics (vs benchmark)
    pub beta: Option<f64>,
    pub alpha: Option<f64>,

    // Tail risk
    pub tail_ratio: f64,
    pub kurtosis: f64,
    pub skewness: f64,

    // Drawdown analysis
    pub avg_drawdown: f64,
    pub avg_drawdown_duration_days: f64,
    pub recovery_factor: f64,
}

/// Calculate Value at Risk using historical simulation
///
/// VaR answers: "What is the maximum loss at X% confidence?"
/// Used by virtually all institutional risk departments.
pub fn calculate_var(returns: &[f64], confidence: f64) -> f64 {
    if returns.is_empty() {
        return 0.0;
    }

    let mut sorted = returns.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let index = ((1.0 - confidence) * sorted.len() as f64).floor() as usize;
    let index = index.min(sorted.len() - 1);

    // VaR is typically expressed as a positive number (loss)
    -sorted[index]
}

/// Calculate Conditional VaR (Expected Shortfall)
///
/// CVaR answers: "What is the average loss beyond VaR?"
/// More robust than VaR for tail risk (required by Basel III).
pub fn calculate_cvar(returns: &[f64], confidence: f64) -> f64 {
    if returns.is_empty() {
        return 0.0;
    }

    let mut sorted = returns.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let cutoff_index = ((1.0 - confidence) * sorted.len() as f64).floor() as usize;
    let cutoff_index = cutoff_index.max(1);

    let tail_returns: Vec<f64> = sorted.iter().take(cutoff_index).copied().collect();

    if tail_returns.is_empty() {
        return 0.0;
    }

    let sum: f64 = tail_returns.iter().sum();
    -sum / tail_returns.len() as f64
}

/// Calculate Calmar Ratio
///
/// Calmar = Annualized Return / Max Drawdown
/// Preferred by CTAs and trend followers.
pub fn calculate_calmar_ratio(annualized_return: f64, max_drawdown: f64) -> f64 {
    if max_drawdown == 0.0 || max_drawdown.abs() < 1e-10 {
        return if annualized_return > 0.0 {
            f64::INFINITY
        } else {
            0.0
        };
    }
    annualized_return / max_drawdown.abs()
}

/// Calculate Information Ratio
///
/// IR = (Portfolio Return - Benchmark Return) / Tracking Error
/// Measures skill relative to benchmark. Used by all active managers.
pub fn calculate_information_ratio(
    portfolio_returns: &[f64],
    benchmark_returns: &[f64],
) -> Option<f64> {
    if portfolio_returns.len() != benchmark_returns.len() || portfolio_returns.is_empty() {
        return None;
    }

    let excess_returns: Vec<f64> = portfolio_returns
        .iter()
        .zip(benchmark_returns.iter())
        .map(|(p, b)| p - b)
        .collect();

    let mean_excess: f64 = excess_returns.iter().sum::<f64>() / excess_returns.len() as f64;

    let variance: f64 = excess_returns
        .iter()
        .map(|r| (r - mean_excess).powi(2))
        .sum::<f64>()
        / excess_returns.len() as f64;

    let tracking_error = variance.sqrt();

    if tracking_error < 1e-10 {
        return None;
    }

    // Annualize (assuming daily returns)
    Some((mean_excess * 252.0) / (tracking_error * 252.0_f64.sqrt()))
}

/// Calculate Beta (market sensitivity)
///
/// Beta = Cov(portfolio, market) / Var(market)
/// Core CAPM metric used by all systematic funds.
pub fn calculate_beta(portfolio_returns: &[f64], market_returns: &[f64]) -> Option<f64> {
    if portfolio_returns.len() != market_returns.len() || portfolio_returns.len() < 2 {
        return None;
    }

    let n = portfolio_returns.len() as f64;
    let mean_p: f64 = portfolio_returns.iter().sum::<f64>() / n;
    let mean_m: f64 = market_returns.iter().sum::<f64>() / n;

    let covariance: f64 = portfolio_returns
        .iter()
        .zip(market_returns.iter())
        .map(|(p, m)| (p - mean_p) * (m - mean_m))
        .sum::<f64>()
        / n;

    let market_variance: f64 = market_returns
        .iter()
        .map(|m| (m - mean_m).powi(2))
        .sum::<f64>()
        / n;

    if market_variance < 1e-10 {
        return None;
    }

    Some(covariance / market_variance)
}

/// Calculate Alpha (excess return)
///
/// Alpha = Portfolio Return - (Risk-free + Beta * (Market - Risk-free))
/// Jensen's Alpha measures manager skill.
pub fn calculate_alpha(
    portfolio_return: f64,
    market_return: f64,
    beta: f64,
    risk_free_rate: f64,
) -> f64 {
    portfolio_return - (risk_free_rate + beta * (market_return - risk_free_rate))
}

/// Calculate Omega Ratio
///
/// Omega = E[max(R - threshold, 0)] / E[max(threshold - R, 0)]
/// Captures all moments of the return distribution.
pub fn calculate_omega_ratio(returns: &[f64], threshold: f64) -> f64 {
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

/// Calculate Tail Ratio
///
/// Tail Ratio = |95th percentile| / |5th percentile|
/// Measures asymmetry of tails. > 1.0 means fatter right tail.
pub fn calculate_tail_ratio(returns: &[f64]) -> f64 {
    if returns.len() < 20 {
        return 1.0;
    }

    let mut sorted = returns.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let p5_idx = (0.05 * sorted.len() as f64).floor() as usize;
    let p95_idx = (0.95 * sorted.len() as f64).floor() as usize;

    let left_tail = sorted[p5_idx].abs();
    let right_tail = sorted[p95_idx].abs();

    if left_tail < 1e-10 {
        return if right_tail > 0.0 { f64::INFINITY } else { 1.0 };
    }

    right_tail / left_tail
}

/// Calculate Skewness
///
/// Measures asymmetry of returns. Negative = more downside outliers.
pub fn calculate_skewness(returns: &[f64]) -> f64 {
    if returns.len() < 3 {
        return 0.0;
    }

    let n = returns.len() as f64;
    let mean: f64 = returns.iter().sum::<f64>() / n;

    let m2: f64 = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n;
    let m3: f64 = returns.iter().map(|r| (r - mean).powi(3)).sum::<f64>() / n;

    let std_dev = m2.sqrt();
    if std_dev < 1e-10 {
        return 0.0;
    }

    m3 / std_dev.powi(3)
}

/// Calculate Kurtosis (excess)
///
/// Measures tail heaviness. > 0 = fatter tails than normal.
pub fn calculate_kurtosis(returns: &[f64]) -> f64 {
    if returns.len() < 4 {
        return 0.0;
    }

    let n = returns.len() as f64;
    let mean: f64 = returns.iter().sum::<f64>() / n;

    let m2: f64 = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n;
    let m4: f64 = returns.iter().map(|r| (r - mean).powi(4)).sum::<f64>() / n;

    let variance = m2;
    if variance < 1e-10 {
        return 0.0;
    }

    (m4 / variance.powi(2)) - 3.0 // Excess kurtosis (normal = 0)
}

/// Calculate Recovery Factor
///
/// Recovery Factor = Total Return / Max Drawdown
/// How efficiently the strategy recovers from drawdowns.
pub fn calculate_recovery_factor(total_return: f64, max_drawdown: f64) -> f64 {
    if max_drawdown.abs() < 1e-10 {
        return if total_return > 0.0 {
            f64::INFINITY
        } else {
            0.0
        };
    }
    total_return / max_drawdown.abs()
}

/// Compute comprehensive risk metrics from equity curve
pub fn compute_risk_metrics(
    equity_curve: &[f64],
    benchmark_returns: Option<&[f64]>,
    risk_free_rate: f64,
) -> RiskMetrics {
    // Calculate daily returns
    let returns: Vec<f64> = equity_curve
        .windows(2)
        .map(|w| (w[1] - w[0]) / w[0])
        .collect();

    if returns.is_empty() {
        return RiskMetrics::default();
    }

    // Basic stats
    let mean_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
    let annualized_return = mean_return * 252.0;

    // Max drawdown
    let mut peak = equity_curve[0];
    let mut max_dd = 0.0_f64;
    let mut drawdowns = Vec::new();

    for &eq in equity_curve.iter() {
        if eq > peak {
            peak = eq;
        }
        let dd = (peak - eq) / peak;
        if dd > max_dd {
            max_dd = dd;
        }
        drawdowns.push(dd);
    }

    let avg_drawdown = if drawdowns.is_empty() {
        0.0
    } else {
        drawdowns.iter().sum::<f64>() / drawdowns.len() as f64
    };

    // VaR / CVaR
    let var_95 = calculate_var(&returns, 0.95);
    let var_99 = calculate_var(&returns, 0.99);
    let cvar_95 = calculate_cvar(&returns, 0.95);
    let cvar_99 = calculate_cvar(&returns, 0.99);

    // Ratios
    let calmar_ratio = calculate_calmar_ratio(annualized_return, max_dd);
    let omega_ratio = calculate_omega_ratio(&returns, 0.0);
    let tail_ratio = calculate_tail_ratio(&returns);
    let skewness = calculate_skewness(&returns);
    let kurtosis = calculate_kurtosis(&returns);

    let total_return =
        (equity_curve.last().unwrap_or(&1.0) / equity_curve.first().unwrap_or(&1.0)) - 1.0;
    let recovery_factor = calculate_recovery_factor(total_return, max_dd);

    // Benchmark-relative metrics
    let (information_ratio, beta, alpha, treynor_ratio) = if let Some(bench) = benchmark_returns {
        let ir = calculate_information_ratio(&returns, bench);
        let b = calculate_beta(&returns, bench);

        let bench_mean: f64 = bench.iter().sum::<f64>() / bench.len() as f64;
        let a = b.map(|beta_val| {
            calculate_alpha(
                annualized_return,
                bench_mean * 252.0,
                beta_val,
                risk_free_rate,
            )
        });

        let treynor = b.map(|beta_val| {
            if beta_val.abs() > 1e-10 {
                (annualized_return - risk_free_rate) / beta_val
            } else {
                0.0
            }
        });

        (ir, b, a, treynor)
    } else {
        (None, None, None, None)
    };

    RiskMetrics {
        var_95,
        var_99,
        cvar_95,
        cvar_99,
        calmar_ratio,
        information_ratio,
        treynor_ratio,
        omega_ratio,
        beta,
        alpha,
        tail_ratio,
        kurtosis,
        skewness,
        avg_drawdown,
        avg_drawdown_duration_days: 0.0, // Would need more complex tracking
        recovery_factor,
    }
}

impl Default for RiskMetrics {
    fn default() -> Self {
        Self {
            var_95: 0.0,
            var_99: 0.0,
            cvar_95: 0.0,
            cvar_99: 0.0,
            calmar_ratio: 0.0,
            information_ratio: None,
            treynor_ratio: None,
            omega_ratio: 1.0,
            beta: None,
            alpha: None,
            tail_ratio: 1.0,
            kurtosis: 0.0,
            skewness: 0.0,
            avg_drawdown: 0.0,
            avg_drawdown_duration_days: 0.0,
            recovery_factor: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_var_calculation() {
        let returns = vec![
            -0.05, -0.03, -0.01, 0.01, 0.02, 0.03, 0.04, 0.05, 0.02, 0.01,
        ];
        let var_95 = calculate_var(&returns, 0.95);
        assert!(var_95 > 0.0); // VaR should be positive (representing loss)
    }

    #[test]
    fn test_cvar_greater_than_var() {
        let returns = vec![
            -0.10, -0.08, -0.05, -0.02, 0.01, 0.02, 0.03, 0.04, 0.05, 0.06,
        ];
        let var_95 = calculate_var(&returns, 0.95);
        let cvar_95 = calculate_cvar(&returns, 0.95);
        assert!(cvar_95 >= var_95); // CVaR should be at least as large as VaR
    }

    #[test]
    fn test_calmar_ratio() {
        let calmar = calculate_calmar_ratio(0.20, 0.10); // 20% return, 10% max DD
        assert!((calmar - 2.0).abs() < 0.001);
    }

    #[test]
    fn test_omega_ratio() {
        let returns = vec![0.01, 0.02, 0.03, -0.01, -0.02, 0.04];
        let omega = calculate_omega_ratio(&returns, 0.0);
        assert!(omega > 1.0); // More gains than losses
    }
}
