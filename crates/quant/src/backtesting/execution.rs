//! Optimal Execution Algorithms
//!
//! Market impact models and execution algorithms for realistic backtesting.

use serde::{Deserialize, Serialize};

/// Market impact model types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImpactModel {
    Linear { coefficient: f64 },      // Impact = coef * volume_fraction
    SquareRoot { coefficient: f64 },  // Impact = coef * sqrt(volume_fraction)
    PowerLaw { coef: f64, exp: f64 }, // Impact = coef * volume_fraction^exp
}

impl Default for ImpactModel {
    fn default() -> Self {
        // Square-root model is most commonly used (Almgren-Chriss)
        ImpactModel::SquareRoot { coefficient: 0.1 }
    }
}

/// Execution configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub impact_model: ImpactModel,
    pub spread_bps: f64,       // Bid-ask spread in basis points
    pub slippage_bps: f64,     // Additional slippage
    pub latency_ms: u32,       // Execution latency in milliseconds
    pub fill_probability: f64, // Probability of getting filled
    pub partial_fill_enabled: bool,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            impact_model: ImpactModel::default(),
            spread_bps: 5.0,   // 5 bps spread
            slippage_bps: 2.0, // 2 bps slippage
            latency_ms: 10,
            fill_probability: 0.95,
            partial_fill_enabled: true,
        }
    }
}

/// Execution result for a single order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub requested_quantity: f64,
    pub filled_quantity: f64,
    pub average_price: f64,
    pub market_impact_cost: f64,
    pub spread_cost: f64,
    pub slippage_cost: f64,
    pub total_cost_bps: f64,
    pub execution_time_ms: u32,
}

/// Calculate market impact cost
pub fn calculate_market_impact(
    model: &ImpactModel,
    volume_fraction: f64, // Order size / ADV
    price: f64,
) -> f64 {
    let impact_pct = match model {
        ImpactModel::Linear { coefficient } => coefficient * volume_fraction,
        ImpactModel::SquareRoot { coefficient } => coefficient * volume_fraction.sqrt(),
        ImpactModel::PowerLaw { coef, exp } => coef * volume_fraction.powf(*exp),
    };

    price * impact_pct
}

/// Simulate order execution with realistic costs
pub fn simulate_execution(
    order_quantity: f64,
    price: f64,
    average_daily_volume: f64,
    config: &ExecutionConfig,
) -> ExecutionResult {
    let volume_fraction = (order_quantity / average_daily_volume).min(1.0);

    // Market impact
    let market_impact = calculate_market_impact(&config.impact_model, volume_fraction, price);

    // Spread cost (half for crossing)
    let spread_cost = price * (config.spread_bps / 10000.0) / 2.0;

    // Additional slippage
    let slippage_cost = price * (config.slippage_bps / 10000.0);

    // Total execution price
    let execution_price = price + market_impact + spread_cost + slippage_cost;

    // Fill simulation
    let filled_quantity = if config.partial_fill_enabled {
        order_quantity * config.fill_probability
    } else if rand_simple(order_quantity as usize) < config.fill_probability {
        order_quantity
    } else {
        0.0
    };

    let total_cost = market_impact + spread_cost + slippage_cost;
    let total_cost_bps = (total_cost / price) * 10000.0;

    ExecutionResult {
        requested_quantity: order_quantity,
        filled_quantity,
        average_price: execution_price,
        market_impact_cost: market_impact,
        spread_cost,
        slippage_cost,
        total_cost_bps,
        execution_time_ms: config.latency_ms,
    }
}

/// Simple deterministic pseudo-random for reproducibility
fn rand_simple(seed: usize) -> f64 {
    ((seed * 1103515245 + 12345) % (1 << 31)) as f64 / (1 << 31) as f64
}

/// TWAP (Time-Weighted Average Price) execution
#[derive(Debug, Clone)]
pub struct TwapSchedule {
    pub slices: Vec<TwapSlice>,
    pub total_quantity: f64,
    pub duration_minutes: u32,
}

#[derive(Debug, Clone)]
pub struct TwapSlice {
    pub slice_number: u32,
    pub quantity: f64,
    pub target_time_minutes: u32,
}

/// Generate TWAP execution schedule
pub fn generate_twap_schedule(
    total_quantity: f64,
    duration_minutes: u32,
    num_slices: u32,
) -> TwapSchedule {
    let quantity_per_slice = total_quantity / num_slices as f64;
    let time_per_slice = duration_minutes / num_slices;

    let slices: Vec<TwapSlice> = (0..num_slices)
        .map(|i| TwapSlice {
            slice_number: i + 1,
            quantity: quantity_per_slice,
            target_time_minutes: (i + 1) * time_per_slice,
        })
        .collect();

    TwapSchedule {
        slices,
        total_quantity,
        duration_minutes,
    }
}

/// VWAP (Volume-Weighted Average Price) execution
pub fn generate_vwap_schedule(
    total_quantity: f64,
    volume_profile: &[f64], // Historical volume distribution
) -> Vec<f64> {
    let total_volume: f64 = volume_profile.iter().sum();

    if total_volume == 0.0 {
        return vec![total_quantity / volume_profile.len() as f64; volume_profile.len()];
    }

    volume_profile
        .iter()
        .map(|v| total_quantity * (v / total_volume))
        .collect()
}

/// Almgren-Chriss optimal execution trajectory
/// Minimizes expected cost + risk aversion * variance
pub fn almgren_chriss_trajectory(
    total_quantity: f64,
    num_periods: usize,
    risk_aversion: f64,
    volatility: f64,
    impact_coefficient: f64,
) -> Vec<f64> {
    if num_periods == 0 {
        return vec![];
    }

    // Simplified version: exponential decay based on risk aversion
    let kappa = (risk_aversion * volatility.powi(2) / impact_coefficient).sqrt();

    let mut trajectory = Vec::with_capacity(num_periods);
    let mut remaining = total_quantity;

    for t in 0..num_periods {
        let time_remaining = (num_periods - t) as f64;
        let trade_rate = if time_remaining > 0.0 {
            remaining * (1.0 - (-kappa / time_remaining.sqrt()).exp()).min(1.0)
        } else {
            remaining
        };

        let trade = trade_rate.min(remaining);
        trajectory.push(trade);
        remaining -= trade;
    }

    // Ensure we trade everything
    if !trajectory.is_empty() && remaining > 0.0 {
        *trajectory.last_mut().unwrap() += remaining;
    }

    trajectory
}

/// Calculate implementation shortfall
pub fn calculate_implementation_shortfall(
    decision_price: f64,
    execution_prices: &[(f64, f64)], // [(quantity, price), ...]
) -> f64 {
    let total_quantity: f64 = execution_prices.iter().map(|(q, _)| q).sum();
    let total_cost: f64 = execution_prices.iter().map(|(q, p)| q * p).sum();

    if total_quantity == 0.0 {
        return 0.0;
    }

    let avg_execution_price = total_cost / total_quantity;
    let shortfall = (avg_execution_price - decision_price) / decision_price;

    shortfall * 10000.0 // Return in basis points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_market_impact() {
        let model = ImpactModel::SquareRoot { coefficient: 0.1 };
        let impact = calculate_market_impact(&model, 0.04, 100.0);
        assert!(impact > 0.0 && impact < 5.0);
    }

    #[test]
    fn test_twap_schedule() {
        let schedule = generate_twap_schedule(10000.0, 60, 6);
        assert_eq!(schedule.slices.len(), 6);
        let total: f64 = schedule.slices.iter().map(|s| s.quantity).sum();
        assert!((total - 10000.0).abs() < 0.01);
    }

    #[test]
    fn test_almgren_chriss() {
        let trajectory = almgren_chriss_trajectory(10000.0, 10, 0.1, 0.02, 0.001);
        assert_eq!(trajectory.len(), 10);
        let total: f64 = trajectory.iter().sum();
        assert!((total - 10000.0).abs() < 0.01);
    }
}
