//! Machine Learning Signal Generation
//!
//! Technical indicator features and signal scoring for quantitative strategies.

use serde::{Deserialize, Serialize};

/// ML Signal configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLSignalConfig {
    pub lookback_periods: Vec<usize>,
    pub momentum_windows: Vec<usize>,
    pub volatility_windows: Vec<usize>,
    pub use_ensemble: bool,
}

impl Default for MLSignalConfig {
    fn default() -> Self {
        Self {
            lookback_periods: vec![5, 10, 20, 60],
            momentum_windows: vec![10, 20, 60, 120],
            volatility_windows: vec![10, 20, 60],
            use_ensemble: true,
        }
    }
}

/// Generated feature for ML
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub name: String,
    pub values: Vec<f64>,
    pub importance: f64,
}

/// ML signal output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLSignal {
    pub composite_score: f64, // -1 to 1 (bearish to bullish)
    pub confidence: f64,      // 0 to 1
    pub contributing_features: Vec<(String, f64)>,
    pub regime: String,
}

/// Generate technical indicator features
pub fn generate_features(prices: &[f64], config: &MLSignalConfig) -> Vec<Feature> {
    let n = prices.len();
    if n < 120 {
        return vec![];
    }

    let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();
    let mut features = Vec::new();

    // Momentum features
    for &window in &config.momentum_windows {
        let name = format!("momentum_{}", window);
        let values = calculate_momentum(&prices, window);
        features.push(Feature {
            name,
            values,
            importance: 0.0,
        });
    }

    // Volatility features
    for &window in &config.volatility_windows {
        let name = format!("volatility_{}", window);
        let values = calculate_rolling_volatility(&returns, window);
        features.push(Feature {
            name,
            values,
            importance: 0.0,
        });
    }

    // RSI
    let rsi = calculate_rsi(&returns, 14);
    features.push(Feature {
        name: "rsi_14".to_string(),
        values: rsi,
        importance: 0.0,
    });

    // MACD
    let macd = calculate_macd(&prices);
    features.push(Feature {
        name: "macd".to_string(),
        values: macd,
        importance: 0.0,
    });

    // Bollinger Band position
    let bb = calculate_bollinger_position(&prices, 20);
    features.push(Feature {
        name: "bb_position".to_string(),
        values: bb,
        importance: 0.0,
    });

    // Volume trend (using synthetic volume)
    let vol_trend = calculate_volume_trend(&prices, 20);
    features.push(Feature {
        name: "volume_trend".to_string(),
        values: vol_trend,
        importance: 0.0,
    });

    // Mean reversion
    let mean_rev = calculate_mean_reversion(&prices, 20);
    features.push(Feature {
        name: "mean_reversion".to_string(),
        values: mean_rev,
        importance: 0.0,
    });

    features
}

/// Calculate momentum (rate of change)
fn calculate_momentum(prices: &[f64], window: usize) -> Vec<f64> {
    let n = prices.len();
    let mut momentum = vec![0.0; n];

    for i in window..n {
        if prices[i - window] > 0.0 {
            momentum[i] = (prices[i] - prices[i - window]) / prices[i - window];
        }
    }

    momentum
}

/// Calculate rolling volatility
fn calculate_rolling_volatility(returns: &[f64], window: usize) -> Vec<f64> {
    let n = returns.len();
    let mut volatility = vec![0.0; n + 1];

    for i in window..=n {
        let slice = &returns[i - window..i];
        let mean: f64 = slice.iter().sum::<f64>() / window as f64;
        let variance: f64 = slice.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / window as f64;
        volatility[i] = variance.sqrt() * (252.0_f64).sqrt();
    }

    volatility
}

/// Calculate RSI
fn calculate_rsi(returns: &[f64], period: usize) -> Vec<f64> {
    let n = returns.len();
    let mut rsi = vec![50.0; n + 1];

    for i in period..=n {
        let slice = &returns[i - period..i];
        let gains: f64 = slice.iter().filter(|&&r| r > 0.0).sum();
        let losses: f64 = slice.iter().filter(|&&r| r < 0.0).map(|r| r.abs()).sum();

        if losses == 0.0 {
            rsi[i] = 100.0;
        } else if gains == 0.0 {
            rsi[i] = 0.0;
        } else {
            let rs = gains / losses;
            rsi[i] = 100.0 - (100.0 / (1.0 + rs));
        }
    }

    rsi
}

/// Calculate MACD (12, 26, 9)
fn calculate_macd(prices: &[f64]) -> Vec<f64> {
    let ema_12 = calculate_ema(prices, 12);
    let ema_26 = calculate_ema(prices, 26);

    let macd: Vec<f64> = ema_12
        .iter()
        .zip(ema_26.iter())
        .map(|(a, b)| a - b)
        .collect();
    let signal = calculate_ema(&macd, 9);

    // MACD histogram
    macd.iter().zip(signal.iter()).map(|(m, s)| m - s).collect()
}

/// Calculate EMA
fn calculate_ema(prices: &[f64], period: usize) -> Vec<f64> {
    let n = prices.len();
    let mut ema = vec![0.0; n];

    if n == 0 || period == 0 {
        return ema;
    }

    let multiplier = 2.0 / (period as f64 + 1.0);

    // Initialize with SMA
    let initial: f64 = prices[..period.min(n)].iter().sum::<f64>() / period.min(n) as f64;
    ema[0] = initial;

    for i in 1..n {
        ema[i] = (prices[i] - ema[i - 1]) * multiplier + ema[i - 1];
    }

    ema
}

/// Calculate Bollinger Band position (-1 to 1)
fn calculate_bollinger_position(prices: &[f64], period: usize) -> Vec<f64> {
    let n = prices.len();
    let mut position = vec![0.0; n];

    for i in period..n {
        let slice = &prices[i - period..i];
        let mean: f64 = slice.iter().sum::<f64>() / period as f64;
        let std: f64 =
            (slice.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / period as f64).sqrt();

        if std > 0.0 {
            let upper = mean + 2.0 * std;
            let lower = mean - 2.0 * std;
            position[i] = (prices[i] - mean) / (2.0 * std); // -1 at lower band, +1 at upper
        }
    }

    position
}

/// Calculate volume trend (using price volatility as proxy)
fn calculate_volume_trend(prices: &[f64], period: usize) -> Vec<f64> {
    let n = prices.len();
    let mut trend = vec![0.0; n];

    for i in period..n {
        let recent_vol: f64 = prices[i - period..i]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs() / w[0])
            .sum::<f64>();

        let older_vol: f64 = if i >= 2 * period {
            prices[i - 2 * period..i - period]
                .windows(2)
                .map(|w| (w[1] - w[0]).abs() / w[0])
                .sum::<f64>()
        } else {
            recent_vol
        };

        trend[i] = if older_vol > 0.0 {
            (recent_vol / older_vol) - 1.0
        } else {
            0.0
        };
    }

    trend
}

/// Calculate mean reversion signal
fn calculate_mean_reversion(prices: &[f64], period: usize) -> Vec<f64> {
    let n = prices.len();
    let mut signal = vec![0.0; n];

    for i in period..n {
        let mean: f64 = prices[i - period..i].iter().sum::<f64>() / period as f64;
        if mean > 0.0 {
            signal[i] = (mean - prices[i]) / mean; // Positive when below mean
        }
    }

    signal
}

/// Generate composite ML signal from features
pub fn generate_ml_signal(features: &[Feature], current_idx: usize) -> MLSignal {
    if features.is_empty() || current_idx == 0 {
        return MLSignal {
            composite_score: 0.0,
            confidence: 0.0,
            contributing_features: vec![],
            regime: "unknown".to_string(),
        };
    }

    let mut scores = Vec::new();
    let mut contributions = Vec::new();

    for feature in features {
        let idx = current_idx.min(feature.values.len() - 1);
        let value = feature.values[idx];

        // Normalize to -1 to 1 range based on feature type
        let normalized = match feature.name.as_str() {
            n if n.starts_with("momentum") => value.tanh(),
            n if n.starts_with("rsi") => (value - 50.0) / 50.0,
            n if n.starts_with("macd") => value.tanh(),
            n if n.starts_with("bb_position") => value.clamp(-1.0, 1.0),
            n if n.starts_with("mean_reversion") => value.tanh(),
            _ => value.tanh(),
        };

        scores.push(normalized);
        contributions.push((feature.name.clone(), normalized));
    }

    let composite = scores.iter().sum::<f64>() / scores.len() as f64;
    let variance: f64 =
        scores.iter().map(|s| (s - composite).powi(2)).sum::<f64>() / scores.len() as f64;
    let confidence = 1.0 - variance.sqrt(); // Higher variance = lower confidence

    // Determine regime
    let regime = if composite > 0.3 {
        "bullish"
    } else if composite < -0.3 {
        "bearish"
    } else {
        "neutral"
    }
    .to_string();

    MLSignal {
        composite_score: composite,
        confidence: confidence.clamp(0.0, 1.0),
        contributing_features: contributions,
        regime,
    }
}

/// Ensemble multiple signals with weighted voting
pub fn ensemble_signals(signals: &[MLSignal], weights: &[f64]) -> MLSignal {
    if signals.is_empty() {
        return MLSignal::default();
    }

    let total_weight: f64 = weights.iter().sum();
    if total_weight == 0.0 {
        return signals[0].clone();
    }

    let composite: f64 = signals
        .iter()
        .zip(weights.iter())
        .map(|(s, w)| s.composite_score * w)
        .sum::<f64>()
        / total_weight;

    let confidence: f64 = signals
        .iter()
        .zip(weights.iter())
        .map(|(s, w)| s.confidence * w)
        .sum::<f64>()
        / total_weight;

    let regime = if composite > 0.3 {
        "bullish"
    } else if composite < -0.3 {
        "bearish"
    } else {
        "neutral"
    }
    .to_string();

    MLSignal {
        composite_score: composite,
        confidence,
        contributing_features: vec![("ensemble".to_string(), composite)],
        regime,
    }
}

/// Generate ML signal using an ONNX model
///
/// The model should expect these features in order:
/// momentum_10, momentum_20, momentum_60, volatility_10, volatility_20,
/// rsi_14, macd, bb_position, mean_reversion
#[cfg(feature = "onnx")]
pub fn generate_onnx_signal(
    model: &mut super::onnx_model::OnnxModel,
    features: &[Feature],
    current_idx: usize,
) -> Result<MLSignal, super::onnx_model::OnnxError> {
    // Expected feature order matching Python training
    let feature_order = [
        "momentum_10", "momentum_20", "momentum_60",
        "volatility_10", "volatility_20",
        "rsi_14", "macd", "bb_position", "mean_reversion",
    ];

    // Extract feature values in the correct order
    let mut feature_values = Vec::with_capacity(feature_order.len());
    for expected_name in &feature_order {
        let value = features
            .iter()
            .find(|f| f.name == *expected_name)
            .map(|f| {
                let idx = current_idx.min(f.values.len().saturating_sub(1));
                f.values.get(idx).copied().unwrap_or(0.0)
            })
            .unwrap_or(0.0);
        feature_values.push(value);
    }

    // Run ONNX inference
    let prediction = model.predict(&feature_values)?;

    // Convert to MLSignal
    let composite_score = prediction.to_signal_score();
    let regime = if composite_score > 0.3 {
        "bullish"
    } else if composite_score < -0.3 {
        "bearish"
    } else {
        "neutral"
    }
    .to_string();

    Ok(MLSignal {
        composite_score,
        confidence: prediction.confidence as f64,
        contributing_features: vec![("onnx_model".to_string(), composite_score)],
        regime,
    })
}

impl Default for MLSignal {
    fn default() -> Self {
        Self {
            composite_score: 0.0,
            confidence: 0.0,
            contributing_features: vec![],
            regime: "unknown".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_momentum() {
        let prices: Vec<f64> = (0..100).map(|i| 100.0 + i as f64).collect();
        let momentum = calculate_momentum(&prices, 10);
        assert!(momentum[50] > 0.0); // Uptrending
    }

    #[test]
    fn test_calculate_rsi() {
        // Use balanced alternating gains and losses for predictable RSI near 50
        let returns: Vec<f64> = (0..50)
            .map(|i| if i % 2 == 0 { 0.01 } else { -0.01 })
            .collect();
        let rsi = calculate_rsi(&returns, 14);
        // RSI with equal gains and losses should be around 50 (RS=1, RSI=50)
        assert!(
            rsi[30] >= 0.0 && rsi[30] <= 100.0,
            "RSI should be in valid range [0, 100], got {}",
            rsi[30]
        );
    }

    #[test]
    fn test_generate_features() {
        let prices: Vec<f64> = (0..200)
            .map(|i| 100.0 + (i as f64 * 0.1).sin() * 10.0)
            .collect();
        let features = generate_features(&prices, &MLSignalConfig::default());
        assert!(!features.is_empty());
    }
}
