//! Feature Importance Analysis
//!
//! Tools for understanding which signals drive strategy performance.

use serde::{Deserialize, Serialize};

/// Feature importance result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureImportance {
    pub feature_name: String,
    pub importance_score: f64,
    pub std_error: f64,
    pub rank: usize,
}

/// Permutation importance - measures drop in performance when feature is shuffled
pub fn calculate_permutation_importance(
    returns: &[f64],
    feature_values: &[f64],
    baseline_score: f64,
    n_permutations: usize,
) -> (f64, f64) {
    if returns.len() != feature_values.len() || returns.is_empty() {
        return (0.0, 0.0);
    }

    let mut scores = Vec::with_capacity(n_permutations);
    let n = returns.len();

    for seed in 0..n_permutations {
        // Simple deterministic shuffle based on seed
        let mut shuffled = feature_values.to_vec();
        for i in 0..n {
            let j = (i + seed * 7 + 3) % n;
            shuffled.swap(i, j);
        }

        // Calculate score with shuffled feature
        let score = calculate_signal_score(returns, &shuffled);
        scores.push(baseline_score - score);
    }

    let mean: f64 = scores.iter().sum::<f64>() / n_permutations as f64;
    let variance: f64 =
        scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n_permutations as f64;

    (mean, variance.sqrt())
}

/// Calculate signal score (correlation with forward returns)
fn calculate_signal_score(returns: &[f64], signal: &[f64]) -> f64 {
    if returns.len() != signal.len() || returns.len() < 2 {
        return 0.0;
    }

    let n = returns.len() as f64;
    let mean_ret: f64 = returns.iter().sum::<f64>() / n;
    let mean_sig: f64 = signal.iter().sum::<f64>() / n;

    let covariance: f64 = returns
        .iter()
        .zip(signal.iter())
        .map(|(r, s)| (r - mean_ret) * (s - mean_sig))
        .sum::<f64>()
        / n;

    let std_ret = (returns.iter().map(|r| (r - mean_ret).powi(2)).sum::<f64>() / n).sqrt();
    let std_sig = (signal.iter().map(|s| (s - mean_sig).powi(2)).sum::<f64>() / n).sqrt();

    if std_ret < 1e-10 || std_sig < 1e-10 {
        return 0.0;
    }

    covariance / (std_ret * std_sig)
}

/// Mean Decrease in Accuracy (MDA) - importance based on predictive power
pub fn calculate_mda_importance(
    returns: &[f64],
    features: &[(&str, Vec<f64>)],
) -> Vec<FeatureImportance> {
    let baseline = calculate_ensemble_score(returns, features);

    let mut importances = Vec::new();

    for (idx, (name, values)) in features.iter().enumerate() {
        let (importance, std_err) = calculate_permutation_importance(returns, values, baseline, 10);

        importances.push(FeatureImportance {
            feature_name: name.to_string(),
            importance_score: importance,
            std_error: std_err,
            rank: 0, // Will be set after sorting
        });
    }

    // Sort by importance and assign ranks
    importances.sort_by(|a, b| {
        b.importance_score
            .partial_cmp(&a.importance_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (i, imp) in importances.iter_mut().enumerate() {
        imp.rank = i + 1;
    }

    importances
}

/// Calculate ensemble score from multiple features
fn calculate_ensemble_score(returns: &[f64], features: &[(&str, Vec<f64>)]) -> f64 {
    if features.is_empty() || returns.is_empty() {
        return 0.0;
    }

    // Simple average of individual correlations
    let total: f64 = features
        .iter()
        .map(|(_, values)| calculate_signal_score(returns, values).abs())
        .sum();

    total / features.len() as f64
}

/// SHAP-style contribution analysis (simplified)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalContribution {
    pub signal_name: String,
    pub contribution: f64,
    pub direction: String, // "positive" or "negative"
}

/// Calculate signal contributions to final return
pub fn calculate_signal_contributions(
    returns: &[f64],
    signals: &[(&str, Vec<f64>)],
) -> Vec<SignalContribution> {
    let mut contributions = Vec::new();

    for (name, values) in signals {
        let correlation = calculate_signal_score(returns, values);
        let total_return: f64 = returns.iter().sum();

        // Estimate contribution as correlation * average return * signal strength
        let signal_strength: f64 =
            values.iter().map(|v| v.abs()).sum::<f64>() / values.len() as f64;
        let contribution = correlation * total_return * signal_strength;

        contributions.push(SignalContribution {
            signal_name: name.to_string(),
            contribution,
            direction: if correlation > 0.0 {
                "positive".to_string()
            } else {
                "negative".to_string()
            },
        });
    }

    contributions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_score() {
        let returns = vec![0.01, 0.02, -0.01, 0.015, 0.005];
        let signal = vec![1.0, 1.0, -1.0, 1.0, 0.5];
        let score = calculate_signal_score(&returns, &signal);
        assert!(score > 0.5); // Should be highly correlated
    }

    #[test]
    fn test_permutation_importance() {
        let returns: Vec<f64> = (0..100).map(|i| (i as f64 * 0.01).sin() * 0.02).collect();
        let signal: Vec<f64> = (0..100).map(|i| (i as f64 * 0.01).sin()).collect();
        let baseline = calculate_signal_score(&returns, &signal);
        let (importance, _) = calculate_permutation_importance(&returns, &signal, baseline, 5);
        assert!(importance > 0.0);
    }
}
