//! Purged Cross-Validation for Time Series
//!
//! Prevents lookahead bias in backtesting by implementing
//! embargo periods between training and test sets.

use serde::{Deserialize, Serialize};

/// Configuration for purged cross-validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgedCVConfig {
    pub n_splits: usize,    // Number of CV folds
    pub embargo_pct: f64,   // Percentage of data to embargo after test set
    pub purge_pct: f64,     // Percentage of data to purge before test set
    pub test_size_pct: f64, // Size of test set as percentage
}

impl Default for PurgedCVConfig {
    fn default() -> Self {
        Self {
            n_splits: 5,
            embargo_pct: 0.01,   // 1% embargo
            purge_pct: 0.01,     // 1% purge
            test_size_pct: 0.20, // 20% test
        }
    }
}

/// A single CV split with indices
#[derive(Debug, Clone)]
pub struct CVSplit {
    pub train_indices: Vec<usize>,
    pub test_indices: Vec<usize>,
    pub purge_indices: Vec<usize>, // Indices removed to prevent leakage
    pub embargo_indices: Vec<usize>, // Indices embargoed after test
}

/// Results from purged cross-validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgedCVResult {
    pub n_splits: usize,
    pub train_scores: Vec<f64>,
    pub test_scores: Vec<f64>,
    pub mean_train_score: f64,
    pub mean_test_score: f64,
    pub std_test_score: f64,
    pub overfitting_score: f64, // train - test score difference
    pub effective_samples: usize,
}

/// Generate purged cross-validation splits
///
/// Key features:
/// - Purge: Remove samples before test set to prevent lookahead
/// - Embargo: Remove samples after test set to prevent leakage
pub fn generate_purged_cv_splits(n_samples: usize, config: &PurgedCVConfig) -> Vec<CVSplit> {
    let mut splits = Vec::new();
    let test_size = (n_samples as f64 * config.test_size_pct) as usize;
    let purge_size = (n_samples as f64 * config.purge_pct) as usize;
    let embargo_size = (n_samples as f64 * config.embargo_pct) as usize;

    // Calculate step size for moving test window
    let available = n_samples.saturating_sub(test_size);
    let step = available / config.n_splits.max(1);

    for i in 0..config.n_splits {
        let test_start = i * step;
        let test_end = (test_start + test_size).min(n_samples);

        // Purge window: just before test
        let purge_start = test_start.saturating_sub(purge_size);
        let purge_end = test_start;

        // Embargo window: just after test
        let embargo_start = test_end;
        let embargo_end = (test_end + embargo_size).min(n_samples);

        // Test indices
        let test_indices: Vec<usize> = (test_start..test_end).collect();

        // Purge indices (removed from training)
        let purge_indices: Vec<usize> = (purge_start..purge_end).collect();

        // Embargo indices (removed from training)
        let embargo_indices: Vec<usize> = (embargo_start..embargo_end).collect();

        // Train indices: everything except test, purge, and embargo
        let excluded: std::collections::HashSet<usize> = test_indices
            .iter()
            .chain(purge_indices.iter())
            .chain(embargo_indices.iter())
            .cloned()
            .collect();

        let train_indices: Vec<usize> = (0..n_samples).filter(|i| !excluded.contains(i)).collect();

        splits.push(CVSplit {
            train_indices,
            test_indices,
            purge_indices,
            embargo_indices,
        });
    }

    splits
}

/// Combinatorial Purged Cross-Validation (CPCV)
///
/// More robust than standard k-fold for financial time series.
/// Generates all combinations of train/test paths.
pub fn generate_combinatorial_purged_cv(
    n_samples: usize,
    n_groups: usize,
    n_test_groups: usize,
    embargo_pct: f64,
) -> Vec<CVSplit> {
    let group_size = n_samples / n_groups;
    let embargo_size = (n_samples as f64 * embargo_pct) as usize;

    // Generate group boundaries
    let group_bounds: Vec<(usize, usize)> = (0..n_groups)
        .map(|i| (i * group_size, ((i + 1) * group_size).min(n_samples)))
        .collect();

    // Generate all combinations of test groups
    let combinations = generate_combinations(n_groups, n_test_groups);

    let mut splits = Vec::new();

    for test_group_indices in combinations {
        // Collect test indices
        let mut test_indices = Vec::new();
        for &group_idx in &test_group_indices {
            let (start, end) = group_bounds[group_idx];
            test_indices.extend(start..end);
        }

        // Calculate embargo zones around test groups
        let mut embargo_indices = Vec::new();
        for &group_idx in &test_group_indices {
            let (start, end) = group_bounds[group_idx];
            // Before test group
            let embargo_before_start = start.saturating_sub(embargo_size);
            embargo_indices.extend(embargo_before_start..start);
            // After test group
            let embargo_after_end = (end + embargo_size).min(n_samples);
            embargo_indices.extend(end..embargo_after_end);
        }

        // Train indices: everything not in test or embargo
        let excluded: std::collections::HashSet<usize> = test_indices
            .iter()
            .chain(embargo_indices.iter())
            .cloned()
            .collect();

        let train_indices: Vec<usize> = (0..n_samples).filter(|i| !excluded.contains(i)).collect();

        splits.push(CVSplit {
            train_indices,
            test_indices,
            purge_indices: Vec::new(),
            embargo_indices,
        });
    }

    splits
}

/// Generate combinations of k items from n
fn generate_combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k > n || k == 0 {
        return vec![];
    }

    let mut result = Vec::new();
    let mut combination = Vec::with_capacity(k);
    generate_combinations_helper(0, n, k, &mut combination, &mut result);
    result
}

fn generate_combinations_helper(
    start: usize,
    n: usize,
    k: usize,
    current: &mut Vec<usize>,
    result: &mut Vec<Vec<usize>>,
) {
    if current.len() == k {
        result.push(current.clone());
        return;
    }

    for i in start..n {
        current.push(i);
        generate_combinations_helper(i + 1, n, k, current, result);
        current.pop();
    }
}

/// Run purged CV and calculate statistics
pub fn run_purged_cv<F>(returns: &[f64], config: &PurgedCVConfig, score_fn: F) -> PurgedCVResult
where
    F: Fn(&[f64], &[f64]) -> f64, // (train_returns, test_returns) -> score
{
    let splits = generate_purged_cv_splits(returns.len(), config);

    let mut train_scores = Vec::new();
    let mut test_scores = Vec::new();
    let mut effective_samples = 0;

    for split in &splits {
        // Extract train/test data
        let train_data: Vec<f64> = split.train_indices.iter().map(|&i| returns[i]).collect();
        let test_data: Vec<f64> = split.test_indices.iter().map(|&i| returns[i]).collect();

        if train_data.is_empty() || test_data.is_empty() {
            continue;
        }

        let train_score = score_fn(&train_data, &train_data);
        let test_score = score_fn(&train_data, &test_data);

        train_scores.push(train_score);
        test_scores.push(test_score);
        effective_samples += split.test_indices.len();
    }

    let n = test_scores.len() as f64;
    let mean_train = if n > 0.0 {
        train_scores.iter().sum::<f64>() / n
    } else {
        0.0
    };
    let mean_test = if n > 0.0 {
        test_scores.iter().sum::<f64>() / n
    } else {
        0.0
    };

    let variance: f64 = test_scores
        .iter()
        .map(|s| (s - mean_test).powi(2))
        .sum::<f64>()
        / n.max(1.0);
    let std_test = variance.sqrt();

    PurgedCVResult {
        n_splits: splits.len(),
        train_scores,
        test_scores,
        mean_train_score: mean_train,
        mean_test_score: mean_test,
        std_test_score: std_test,
        overfitting_score: mean_train - mean_test,
        effective_samples,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_purged_cv_splits() {
        let config = PurgedCVConfig::default();
        let splits = generate_purged_cv_splits(1000, &config);

        assert_eq!(splits.len(), 5);

        for split in &splits {
            // Ensure no overlap between train and test
            let train_set: std::collections::HashSet<_> = split.train_indices.iter().collect();
            for idx in &split.test_indices {
                assert!(!train_set.contains(idx));
            }
        }
    }

    #[test]
    fn test_combinations() {
        let combos = generate_combinations(5, 2);
        assert_eq!(combos.len(), 10); // C(5,2) = 10
    }
}
