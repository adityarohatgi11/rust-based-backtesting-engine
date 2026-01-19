//! Institutional-Grade Backtesting Module
//!
//! Sophisticated backtesting techniques used by hedge funds like
//! Jane Street, Blackrock, and State Street.

pub mod correlation;
pub mod engine;
pub mod execution;
pub mod factor_models;
pub mod feature_importance;
pub mod ml_signals;
pub mod monte_carlo;
#[cfg(feature = "onnx")]
pub mod onnx_model;
pub mod portfolio_opt;
pub mod purged_cv;
pub mod regime_detection;
pub mod risk_metrics;
pub mod stress_test;
pub mod walk_forward;


// Re-export main types
pub use correlation::{build_correlation_matrix, calculate_portfolio_var, CorrelationMatrix};
pub use engine::*;
pub use execution::{
    almgren_chriss_trajectory, generate_twap_schedule, simulate_execution, ExecutionConfig,
    ExecutionResult,
};
pub use factor_models::{run_factor_model, FactorExposure, FactorModelResult};
pub use feature_importance::{calculate_mda_importance, FeatureImportance};
pub use ml_signals::{ensemble_signals, generate_features, generate_ml_signal, Feature, MLSignal};
pub use monte_carlo::{MonteCarloConfig, MonteCarloEngine, MonteCarloResult};
pub use portfolio_opt::{optimize_portfolio, OptimizationMethod, OptimizationResult};
pub use purged_cv::{generate_purged_cv_splits, run_purged_cv, PurgedCVConfig, PurgedCVResult};
pub use regime_detection::{analyze_regimes, detect_regime, MarketRegime};
pub use risk_metrics::{calculate_cvar, calculate_var, compute_risk_metrics, RiskMetrics};
pub use stress_test::{run_stress_test, CrisisScenario, StressTestResult};
pub use walk_forward::{WalkForwardConfig, WalkForwardEngine, WalkForwardResult};

#[cfg(feature = "onnx")]
pub use onnx_model::{OnnxError, OnnxModel, OnnxPrediction};
