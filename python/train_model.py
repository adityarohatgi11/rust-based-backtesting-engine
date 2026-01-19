#!/usr/bin/env python3
"""
Example ML Model Training Script

Trains trading signal models and exports them to ONNX format for use in Rust.

Usage:
    python train_model.py --model rf --output models/signal_model.onnx
"""

import argparse
import numpy as np
import pandas as pd
from pathlib import Path

from sklearn.ensemble import RandomForestClassifier, GradientBoostingClassifier
from sklearn.preprocessing import StandardScaler
from sklearn.pipeline import Pipeline
from sklearn.model_selection import train_test_split
from skl2onnx import convert_sklearn
from skl2onnx.common.data_types import FloatTensorType


def generate_synthetic_data(n_samples: int = 10000) -> tuple[np.ndarray, np.ndarray]:
    """Generate synthetic trading features and labels for demonstration."""
    np.random.seed(42)
    
    # Simulate price-based features
    momentum_10 = np.random.randn(n_samples) * 0.1
    momentum_20 = np.random.randn(n_samples) * 0.08
    momentum_60 = np.random.randn(n_samples) * 0.05
    volatility_10 = np.abs(np.random.randn(n_samples)) * 0.2
    volatility_20 = np.abs(np.random.randn(n_samples)) * 0.15
    rsi = np.random.uniform(20, 80, n_samples)
    macd = np.random.randn(n_samples) * 0.02
    bb_position = np.random.uniform(-1, 1, n_samples)
    mean_reversion = np.random.randn(n_samples) * 0.05
    
    X = np.column_stack([
        momentum_10, momentum_20, momentum_60,
        volatility_10, volatility_20,
        rsi, macd, bb_position, mean_reversion
    ])
    
    # Generate labels based on a simple rule (for demonstration)
    # In practice, you'd use actual returns as labels
    signal = (
        0.3 * momentum_10 + 
        0.2 * momentum_20 + 
        0.1 * (rsi - 50) / 50 +
        0.2 * macd +
        np.random.randn(n_samples) * 0.1
    )
    y = (signal > 0).astype(int)  # 1 = buy, 0 = sell/hold
    
    return X, y


def train_random_forest(X: np.ndarray, y: np.ndarray) -> Pipeline:
    """Train a Random Forest classifier with preprocessing."""
    pipeline = Pipeline([
        ('scaler', StandardScaler()),
        ('classifier', RandomForestClassifier(
            n_estimators=100,
            max_depth=10,
            min_samples_leaf=50,
            random_state=42,
            n_jobs=-1
        ))
    ])
    pipeline.fit(X, y)
    return pipeline


def train_gradient_boosting(X: np.ndarray, y: np.ndarray) -> Pipeline:
    """Train a Gradient Boosting classifier with preprocessing."""
    pipeline = Pipeline([
        ('scaler', StandardScaler()),
        ('classifier', GradientBoostingClassifier(
            n_estimators=100,
            max_depth=5,
            learning_rate=0.1,
            random_state=42
        ))
    ])
    pipeline.fit(X, y)
    return pipeline


def export_to_onnx(model: Pipeline, n_features: int, output_path: Path) -> None:
    """Export sklearn pipeline to ONNX format."""
    initial_type = [('float_input', FloatTensorType([None, n_features]))]
    
    onnx_model = convert_sklearn(
        model, 
        initial_types=initial_type,
        target_opset=15,
        options={'zipmap': False}  # Return raw probabilities
    )
    
    output_path.parent.mkdir(parents=True, exist_ok=True)
    with open(output_path, 'wb') as f:
        f.write(onnx_model.SerializeToString())
    
    print(f"Model exported to: {output_path}")


def validate_onnx(onnx_path: Path, X_test: np.ndarray, sklearn_model: Pipeline) -> None:
    """Validate ONNX model predictions match sklearn."""
    import onnxruntime as ort
    
    session = ort.InferenceSession(str(onnx_path))
    input_name = session.get_inputs()[0].name
    
    # Get sklearn predictions
    sklearn_proba = sklearn_model.predict_proba(X_test[:10])
    
    # Get ONNX predictions
    onnx_output = session.run(None, {input_name: X_test[:10].astype(np.float32)})
    onnx_proba = onnx_output[1]  # probabilities
    
    # Compare
    max_diff = np.max(np.abs(sklearn_proba - onnx_proba))
    print(f"Max prediction difference: {max_diff:.6f}")
    
    if max_diff < 1e-5:
        print("Validation PASSED: ONNX predictions match sklearn")
    else:
        print("Validation WARNING: Small differences detected (may be acceptable)")


FEATURE_NAMES = [
    'momentum_10', 'momentum_20', 'momentum_60',
    'volatility_10', 'volatility_20',
    'rsi_14', 'macd', 'bb_position', 'mean_reversion'
]


def main():
    parser = argparse.ArgumentParser(description='Train and export ML models to ONNX')
    parser.add_argument('--model', choices=['rf', 'gb'], default='rf',
                        help='Model type: rf (Random Forest) or gb (Gradient Boosting)')
    parser.add_argument('--output', type=Path, default=Path('models/signal_model.onnx'),
                        help='Output path for ONNX model')
    parser.add_argument('--validate', action='store_true',
                        help='Validate ONNX output matches sklearn')
    args = parser.parse_args()
    
    print("Generating synthetic training data...")
    X, y = generate_synthetic_data()
    X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.2, random_state=42)
    
    print(f"Training {args.model.upper()} model...")
    if args.model == 'rf':
        model = train_random_forest(X_train, y_train)
    else:
        model = train_gradient_boosting(X_train, y_train)
    
    # Evaluate
    accuracy = model.score(X_test, y_test)
    print(f"Test accuracy: {accuracy:.4f}")
    
    # Export to ONNX
    print("Exporting to ONNX...")
    export_to_onnx(model, X.shape[1], args.output)
    
    # Validate if requested
    if args.validate:
        print("Validating ONNX model...")
        validate_onnx(args.output, X_test, model)
    
    print("\nFeature order (must match Rust feature generation):")
    for i, name in enumerate(FEATURE_NAMES):
        print(f"  {i}: {name}")


if __name__ == '__main__':
    main()
