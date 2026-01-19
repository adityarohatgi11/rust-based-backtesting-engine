//! ONNX Model Loading and Inference
//!
//! Load pre-trained ML models exported from Python and run inference in Rust.
//!
//! # Example
//!
//! ```ignore
//! use quant::backtesting::onnx_model::OnnxModel;
//!
//! let mut model = OnnxModel::load("models/signal_model.onnx")?;
//! let features = vec![0.1, 0.05, 0.02, 0.15, 0.12, 55.0, 0.01, 0.3, -0.02];
//! let prediction = model.predict(&features)?;
//! ```

use ort::session::Session;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur during ONNX model operations
#[derive(Error, Debug)]
pub enum OnnxError {
    #[error("Failed to load ONNX model: {0}")]
    LoadError(String),

    #[error("Inference failed: {0}")]
    InferenceError(String),

    #[error("Invalid input shape: expected {expected} features, got {got}")]
    ShapeError { expected: usize, got: usize },

    #[error("ORT error: {0}")]
    OrtError(#[from] ort::Error),
}

/// ONNX model wrapper for ML inference
pub struct OnnxModel {
    session: Session,
    n_features: usize,
}

/// Prediction result from ONNX model
#[derive(Debug, Clone)]
pub struct OnnxPrediction {
    /// Predicted class (0 = sell/hold, 1 = buy)
    pub class: i64,
    /// Probability of each class [p_sell, p_buy]
    pub probabilities: Vec<f32>,
    /// Confidence (probability of predicted class)
    pub confidence: f32,
}

impl OnnxModel {
    /// Load an ONNX model from a file path
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, OnnxError> {
        let path = path.as_ref();

        let session = Session::builder()
            .map_err(|e| OnnxError::LoadError(e.to_string()))?
            .commit_from_file(path)
            .map_err(|e| OnnxError::LoadError(format!("{}: {}", path.display(), e)))?;

        // Get input metadata
        let inputs = session.inputs();
        if inputs.is_empty() {
            return Err(OnnxError::LoadError("Model has no inputs".to_string()));
        }

        // Default to 9 features (matching our training script)
        let n_features = 9_usize;

        tracing::info!(
            "Loaded ONNX model from {} with {} expected features",
            path.display(),
            n_features
        );

        Ok(Self { session, n_features })
    }

    /// Get the expected number of input features
    pub fn n_features(&self) -> usize {
        self.n_features
    }

    /// Run inference on a single sample
    pub fn predict(&mut self, features: &[f64]) -> Result<OnnxPrediction, OnnxError> {
        if features.len() != self.n_features {
            return Err(OnnxError::ShapeError {
                expected: self.n_features,
                got: features.len(),
            });
        }

        // Convert to f32 for ONNX
        let input_data: Vec<f32> = features.iter().map(|&x| x as f32).collect();

        // Create tensor using raw (shape, data) tuple
        let input_tensor = ort::value::Tensor::<f32>::from_array(([1, self.n_features], input_data.into_boxed_slice()))
            .map_err(|e| OnnxError::InferenceError(e.to_string()))?;

        // Run inference
        let outputs = self
            .session
            .run(ort::inputs![input_tensor])
            .map_err(|e| OnnxError::InferenceError(e.to_string()))?;

        // Parse outputs using standalone function
        parse_outputs(&outputs)
    }

    /// Run batch inference on multiple samples
    pub fn predict_batch(&mut self, samples: &[Vec<f64>]) -> Result<Vec<OnnxPrediction>, OnnxError> {
        if samples.is_empty() {
            return Ok(vec![]);
        }

        // Validate all samples have correct feature count
        for sample in samples.iter() {
            if sample.len() != self.n_features {
                return Err(OnnxError::ShapeError {
                    expected: self.n_features,
                    got: sample.len(),
                });
            }
        }

        // Flatten samples into single tensor
        let batch_size = samples.len();
        let input_data: Vec<f32> = samples
            .iter()
            .flat_map(|s| s.iter().map(|&x| x as f32))
            .collect();

        let input_tensor = ort::value::Tensor::<f32>::from_array(([batch_size, self.n_features], input_data.into_boxed_slice()))
            .map_err(|e| OnnxError::InferenceError(e.to_string()))?;

        // Run inference
        let outputs = self
            .session
            .run(ort::inputs![input_tensor])
            .map_err(|e| OnnxError::InferenceError(e.to_string()))?;

        // Parse batch outputs using standalone function
        parse_batch_outputs(&outputs, batch_size)
    }
}

// Standalone function to avoid borrow conflicts
fn parse_outputs(outputs: &ort::session::SessionOutputs<'_>) -> Result<OnnxPrediction, OnnxError> {
    // sklearn classifier exports: output 0 = labels, output 1 = probabilities
    // try_extract_tensor returns (Shape, &[T])
    let class = outputs
        .iter()
        .next()
        .and_then(|(_, value)| {
            value
                .try_extract_tensor::<i64>()
                .ok()
                .and_then(|(_, data)| data.first().copied())
        })
        .unwrap_or(0);

    let probabilities = outputs
        .iter()
        .nth(1)
        .and_then(|(_, value)| {
            value
                .try_extract_tensor::<f32>()
                .ok()
                .map(|(_, data)| data.to_vec())
        })
        .unwrap_or_else(|| vec![0.5, 0.5]);

    let confidence = probabilities.get(class as usize).copied().unwrap_or(0.5);

    Ok(OnnxPrediction {
        class,
        probabilities,
        confidence,
    })
}

fn parse_batch_outputs(
    outputs: &ort::session::SessionOutputs<'_>,
    batch_size: usize,
) -> Result<Vec<OnnxPrediction>, OnnxError> {
    let classes: Vec<i64> = outputs
        .iter()
        .next()
        .and_then(|(_, value)| {
            value
                .try_extract_tensor::<i64>()
                .ok()
                .map(|(_, data)| data.to_vec())
        })
        .unwrap_or_else(|| vec![0; batch_size]);

    let all_probs: Vec<f32> = outputs
        .iter()
        .nth(1)
        .and_then(|(_, value)| {
            value
                .try_extract_tensor::<f32>()
                .ok()
                .map(|(_, data)| data.to_vec())
        })
        .unwrap_or_else(|| vec![0.5; batch_size * 2]);

    let n_classes = if !all_probs.is_empty() {
        all_probs.len() / batch_size
    } else {
        2
    };

    let predictions: Vec<OnnxPrediction> = (0..batch_size)
        .map(|i| {
            let class = classes.get(i).copied().unwrap_or(0);
            let start = i * n_classes;
            let end = start + n_classes;
            let probabilities: Vec<f32> = all_probs
                .get(start..end)
                .map(|s| s.to_vec())
                .unwrap_or_else(|| vec![0.5, 0.5]);
            let confidence = probabilities.get(class as usize).copied().unwrap_or(0.5);

            OnnxPrediction {
                class,
                probabilities,
                confidence,
            }
        })
        .collect();

    Ok(predictions)
}

impl OnnxPrediction {
    /// Convert prediction to trading signal score (-1.0 to 1.0)
    pub fn to_signal_score(&self) -> f64 {
        let p_sell = self.probabilities.first().copied().unwrap_or(0.5) as f64;
        let p_buy = self.probabilities.get(1).copied().unwrap_or(0.5) as f64;
        p_buy - p_sell
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prediction_to_signal() {
        let pred = OnnxPrediction {
            class: 1,
            probabilities: vec![0.2, 0.8],
            confidence: 0.8,
        };

        let score = pred.to_signal_score();
        assert!((score - 0.6).abs() < 0.001);
    }
}
