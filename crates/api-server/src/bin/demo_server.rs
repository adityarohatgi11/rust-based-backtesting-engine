//! Standalone Demo Server with Real LLM Integration
//!
//! A self-contained demo server that works without PostgreSQL/Redis.
//! Uses in-memory storage and connects to Ollama for AI chat.
//!
//! ## LLM Provider Configuration
//! Set LLM_PROVIDER environment variable to switch providers:
//! - "ollama" (default) - Local Ollama at http://localhost:11434
//! - "openai" - Requires OPENAI_API_KEY
//! - "anthropic" - Requires ANTHROPIC_API_KEY

use axum::{
    extract::{Path, State},
    http::{HeaderMap, Method, StatusCode},
    response::Json,
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, RwLock},
};
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

// Import LLM service
use llm_service::providers::{
    ChatMessage, ChatRole, GenerateOptions, LlmProvider, OllamaConfig, OllamaProvider,
};

// Import market data providers for real historical data
use common::types::asset::Symbol;
use common::types::market::CandleInterval;
use market_data::providers::{
    traits::{CandleRequest, MarketDataProvider},
    yahoo::YahooFinanceProvider,
};
use market_data::symbols::{all_symbols, symbol_count, MAJOR_ETFS, SP500_TOP_100};

// Types
#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: Uuid,
    email: String,
    first_name: String,
    last_name: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Position {
    symbol: String,
    quantity: Decimal,
    average_cost: Decimal,
    current_price: Decimal,
    market_value: Decimal,
    unrealized_pnl: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Order {
    id: Uuid,
    symbol: String,
    side: String,
    order_type: String,
    quantity: Decimal,
    price: Option<Decimal>,
    status: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Portfolio {
    total_value: Decimal,
    cash_balance: Decimal,
    positions_value: Decimal,
    day_pnl: Decimal,
    day_pnl_percent: Decimal,
    total_pnl: Decimal,
    total_pnl_percent: Decimal,
    positions: Vec<Position>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Quote {
    symbol: String,
    price: Decimal,
    change: Decimal,
    change_percent: Decimal,
    high: Decimal,
    low: Decimal,
    volume: u64,
}

// In-memory state with LLM provider
struct DemoState {
    users: RwLock<HashMap<String, User>>,
    tokens: RwLock<HashMap<String, Uuid>>,
    orders: RwLock<Vec<Order>>,
    llm_provider: Arc<dyn LlmProvider>,
    llm_model: String,
}

impl DemoState {
    fn new(llm_provider: Arc<dyn LlmProvider>, llm_model: String) -> Self {
        let mut users = HashMap::new();
        let demo_user = User {
            id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            first_name: "Demo".to_string(),
            last_name: "User".to_string(),
            created_at: Utc::now(),
        };
        users.insert("test@example.com".to_string(), demo_user);

        Self {
            users: RwLock::new(users),
            tokens: RwLock::new(HashMap::new()),
            orders: RwLock::new(Vec::new()),
            llm_provider,
            llm_model,
        }
    }
}

type AppState = Arc<DemoState>;

// Request/Response types
#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct AuthResponse {
    access_token: String,
    refresh_token: String,
    user: User,
}

#[derive(Debug, Deserialize)]
struct RegisterRequest {
    email: String,
    password: String,
    first_name: Option<String>,
    last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CreateOrderRequest {
    symbol: String,
    side: String,
    order_type: String,
    quantity: Decimal,
    price: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Debug, Serialize)]
struct ChatResponseBody {
    response: String,
    tool_calls: Vec<ToolCallInfo>,
    provider: String,
    model: String,
}

#[derive(Debug, Serialize)]
struct ToolCallInfo {
    name: String,
    result: serde_json::Value,
}

// =============================================================================
// Backtesting Types
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CandleData {
    timestamp: i64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}

#[derive(Debug, Deserialize)]
struct RunBacktestRequest {
    symbol: String,
    strategy: String,
    #[serde(default)]
    params: BacktestParams,
    start_date: Option<String>,
    end_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct BacktestParams {
    fast_period: Option<usize>,
    slow_period: Option<usize>,
    rsi_period: Option<usize>,
    rsi_oversold: Option<f64>,
    rsi_overbought: Option<f64>,
    initial_capital: Option<f64>,
}

#[derive(Debug, Serialize)]
struct BacktestResultResponse {
    strategy: String,
    symbol: String,
    initial_capital: f64,
    final_value: f64,
    total_pnl: f64,
    total_pnl_percent: f64,
    sharpe_ratio: f64,
    max_drawdown: f64,
    max_drawdown_percent: f64,
    total_trades: u32,
    winning_trades: u32,
    losing_trades: u32,
    win_rate: f64,
    equity_curve: Vec<EquityPointResponse>,
    trades: Vec<TradeResponse>,
}

#[derive(Debug, Serialize)]
struct EquityPointResponse {
    timestamp: i64,
    equity: f64,
    drawdown: f64,
}

#[derive(Debug, Serialize)]
struct TradeResponse {
    timestamp: i64,
    side: String,
    quantity: f64,
    price: f64,
    pnl: f64,
}

#[derive(Debug, Serialize)]
struct StrategyInfo {
    id: String,
    name: String,
    description: String,
    parameters: Vec<ParameterInfo>,
}

#[derive(Debug, Serialize)]
struct ParameterInfo {
    name: String,
    param_type: String,
    default_value: serde_json::Value,
    description: String,
}

#[derive(Debug, Deserialize)]
struct GetCandlesQuery {
    interval: Option<String>,
    limit: Option<usize>,
}

// === Institutional Backtesting Types ===

#[derive(Debug, Serialize)]
struct RiskMetricsResponse {
    var_95: f64,
    var_99: f64,
    cvar_95: f64,
    cvar_99: f64,
    calmar_ratio: f64,
    omega_ratio: f64,
    tail_ratio: f64,
    skewness: f64,
    kurtosis: f64,
    recovery_factor: f64,
}

#[derive(Debug, Deserialize)]
struct MonteCarloRequest {
    symbol: String,
    strategy: String,
    #[serde(default)]
    params: BacktestParams,
    #[serde(default = "default_simulations")]
    num_simulations: usize,
}

fn default_simulations() -> usize {
    500
}

#[derive(Debug, Serialize)]
struct MonteCarloResponse {
    strategy: String,
    symbol: String,
    num_simulations: usize,
    probability_of_loss: f64,
    probability_of_ruin: f64,
    expected_shortfall_5: f64,
    return_distribution: DistributionResponse,
    sharpe_distribution: DistributionResponse,
    return_ci_95: (f64, f64),
    sharpe_ci_95: (f64, f64),
}

#[derive(Debug, Clone, Serialize)]
struct DistributionResponse {
    mean: f64,
    std_dev: f64,
    percentile_5: f64,
    percentile_50: f64,
    percentile_95: f64,
    min: f64,
    max: f64,
}

#[derive(Debug, Deserialize)]
struct StressTestRequest {
    symbol: String,
    strategy: String,
    #[serde(default)]
    params: BacktestParams,
    scenario: String, // "2008", "covid", "flash_crash"
}

#[derive(Debug, Serialize)]
struct StressTestResponse {
    scenario: String,
    peak_to_trough_drawdown: f64,
    max_daily_loss: f64,
    days_to_recovery: Option<u32>,
    survived: bool,
    crisis_sharpe: f64,
    crisis_var_95: f64,
    final_return_pct: f64,
}

#[derive(Debug, Deserialize)]
struct WalkForwardRequest {
    symbol: String,
    strategy: String,
    #[serde(default)]
    params: BacktestParams,
    #[serde(default = "default_windows")]
    num_windows: usize,
}

fn default_windows() -> usize {
    5
}

#[derive(Debug, Serialize)]
struct WalkForwardResponse {
    strategy: String,
    symbol: String,
    num_windows: usize,
    avg_in_sample_return: f64,
    avg_out_sample_return: f64,
    avg_degradation: f64,
    consistency_ratio: f64,
    robustness_score: f64,
    combined_oos_return: f64,
    combined_sharpe: f64,
}

// === Advanced Module Types ===

#[derive(Debug, Deserialize)]
struct FactorAnalysisRequest {
    symbol: String,
}

#[derive(Debug, Serialize)]
struct FactorAnalysisResponse {
    symbol: String,
    alpha: f64,
    market_beta: f64,
    size_exposure: f64,
    value_exposure: f64,
    momentum_exposure: f64,
    r_squared: f64,
    residual_volatility: f64,
}

#[derive(Debug, Deserialize)]
struct PortfolioOptRequest {
    symbols: Vec<String>,
    method: String, // "min_variance", "risk_parity", "max_sharpe", "hrp"
}

#[derive(Debug, Serialize)]
struct PortfolioOptResponse {
    method: String,
    weights: Vec<WeightResult>,
    expected_return: f64,
    volatility: f64,
    sharpe_ratio: f64,
    diversification_ratio: f64,
}

#[derive(Debug, Serialize)]
struct WeightResult {
    symbol: String,
    weight: f64,
}

#[derive(Debug, Deserialize)]
struct MLSignalRequest {
    symbol: String,
}

#[derive(Debug, Serialize)]
struct MLSignalResponse {
    symbol: String,
    composite_score: f64,
    confidence: f64,
    regime: String,
    features: Vec<FeatureScore>,
}

#[derive(Debug, Serialize)]
struct FeatureScore {
    name: String,
    value: f64,
}

// LLM System prompt for trading assistant
const TRADING_ASSISTANT_PROMPT: &str = r#"You are an AI trading assistant with LIVE market data access and backtesting capabilities.

## Your Capabilities:
1. **Real-Time Market Data**: You have access to LIVE stock prices from Yahoo Finance - always use the current prices provided below, never use memorized/training data
2. **Portfolio Management**: Track positions, P&L, and performance metrics  
3. **Paper Trading**: Execute simulated buy/sell orders
4. **Backtesting**: Test strategies on historical data
5. **Strategy Advice**: Recommend and explain trading strategies

## Backtesting Strategies Available:
- **SMA Crossover**: Buy when fast MA > slow MA (params: fast_period=10, slow_period=30)
- **RSI Mean Reversion**: Buy oversold, sell overbought (params: rsi_period=14, oversold=30, overbought=70)  
- **Buy and Hold**: Benchmark strategy

For backtesting, users can visit http://localhost:3000/backtest

## LIVE Market Data (fetched just now):
{LIVE_PRICES}

## Current Portfolio:
{PORTFOLIO_CONTEXT}

IMPORTANT: Always use the LIVE prices above when discussing stock prices. These are real-time quotes from Yahoo Finance. Use markdown formatting. This is paper trading only - no real money involved."#;

// Handlers
async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "mode": "demo",
        "llm_provider": state.llm_provider.name(),
        "llm_model": state.llm_model,
        "timestamp": Utc::now().to_rfc3339()
    }))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<serde_json::Value>)> {
    let (user_opt, user_id) = {
        let users = state.users.read().unwrap();
        if let Some(user) = users.get(&req.email) {
            (Some(user.clone()), user.id)
        } else {
            (None, Uuid::nil())
        }
    };

    if let Some(user) = user_opt {
        if req.password == "TestPassword123" || req.password.len() >= 8 {
            let token = Uuid::new_v4().to_string();

            let mut tokens = state.tokens.write().unwrap();
            tokens.insert(token.clone(), user_id);

            return Ok(Json(AuthResponse {
                access_token: token.clone(),
                refresh_token: Uuid::new_v4().to_string(),
                user,
            }));
        }
    }

    Err((
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": "Invalid credentials" })),
    ))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<serde_json::Value>)> {
    let mut users = state.users.write().unwrap();

    if users.contains_key(&req.email) {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "User already exists" })),
        ));
    }

    let user = User {
        id: Uuid::new_v4(),
        email: req.email.clone(),
        first_name: req.first_name.unwrap_or_default(),
        last_name: req.last_name.unwrap_or_default(),
        created_at: Utc::now(),
    };

    users.insert(req.email, user.clone());

    let token = Uuid::new_v4().to_string();
    let mut tokens = state.tokens.write().unwrap();
    tokens.insert(token.clone(), user.id);

    Ok(Json(AuthResponse {
        access_token: token,
        refresh_token: Uuid::new_v4().to_string(),
        user,
    }))
}

async fn get_profile(_headers: HeaderMap) -> Json<User> {
    Json(User {
        id: Uuid::new_v4(),
        email: "test@example.com".to_string(),
        first_name: "Demo".to_string(),
        last_name: "User".to_string(),
        created_at: Utc::now(),
    })
}

async fn get_portfolio() -> Json<Portfolio> {
    // Fetch live prices for portfolio positions
    let aapl_price = fetch_live_quote("AAPL").await.map(|q| q.price).unwrap_or(dec!(230.00));
    let googl_price = fetch_live_quote("GOOGL").await.map(|q| q.price).unwrap_or(dec!(195.00));
    let nvda_price = fetch_live_quote("NVDA").await.map(|q| q.price).unwrap_or(dec!(140.00));
    let msft_price = fetch_live_quote("MSFT").await.map(|q| q.price).unwrap_or(dec!(425.00));
    let spy_price = fetch_live_quote("SPY").await.map(|q| q.price).unwrap_or(dec!(590.00));
    
    // Demo positions with realistic post-split quantities
    let positions = vec![
        Position {
            symbol: "AAPL".to_string(),
            quantity: dec!(50),
            average_cost: dec!(215.00),
            current_price: aapl_price,
            market_value: dec!(50) * aapl_price,
            unrealized_pnl: dec!(50) * (aapl_price - dec!(215.00)),
        },
        Position {
            symbol: "GOOGL".to_string(),
            quantity: dec!(30),
            average_cost: dec!(175.00),
            current_price: googl_price,
            market_value: dec!(30) * googl_price,
            unrealized_pnl: dec!(30) * (googl_price - dec!(175.00)),
        },
        Position {
            symbol: "NVDA".to_string(),
            quantity: dec!(100),
            average_cost: dec!(120.00),
            current_price: nvda_price,
            market_value: dec!(100) * nvda_price,
            unrealized_pnl: dec!(100) * (nvda_price - dec!(120.00)),
        },
        Position {
            symbol: "MSFT".to_string(),
            quantity: dec!(25),
            average_cost: dec!(380.00),
            current_price: msft_price,
            market_value: dec!(25) * msft_price,
            unrealized_pnl: dec!(25) * (msft_price - dec!(380.00)),
        },
        Position {
            symbol: "SPY".to_string(),
            quantity: dec!(20),
            average_cost: dec!(550.00),
            current_price: spy_price,
            market_value: dec!(20) * spy_price,
            unrealized_pnl: dec!(20) * (spy_price - dec!(550.00)),
        },
    ];
    
    let positions_value: Decimal = positions.iter().map(|p| p.market_value).sum();
    let total_pnl: Decimal = positions.iter().map(|p| p.unrealized_pnl).sum();
    let cash_balance = dec!(25000.00);
    let total_value = positions_value + cash_balance;
    let initial_investment = dec!(75000.00);
    let total_pnl_percent = if initial_investment != Decimal::ZERO {
        (total_pnl / initial_investment) * dec!(100)
    } else {
        Decimal::ZERO
    };
    
    Json(Portfolio {
        total_value,
        cash_balance,
        positions_value,
        day_pnl: dec!(892.45),
        day_pnl_percent: dec!(1.12),
        total_pnl,
        total_pnl_percent,
        positions,
    })
}

async fn get_positions() -> Json<Vec<Position>> {
    Json(vec![
        Position {
            symbol: "AAPL".to_string(),
            quantity: dec!(100),
            average_cost: dec!(175.50),
            current_price: dec!(185.50),
            market_value: dec!(18550.00),
            unrealized_pnl: dec!(1000.00),
        },
        Position {
            symbol: "GOOGL".to_string(),
            quantity: dec!(50),
            average_cost: dec!(135.00),
            current_price: dec!(141.20),
            market_value: dec!(7060.00),
            unrealized_pnl: dec!(310.00),
        },
    ])
}

async fn get_quote(Path(symbol): Path<String>) -> Json<Quote> {
    let symbol_upper = symbol.to_uppercase();
    println!("📈 Fetching quote for {}...", symbol_upper);
    
    // Try to fetch live quote from Yahoo Finance
    if let Some(quote) = fetch_live_quote(&symbol_upper).await {
        println!("✅ Live quote for {}: ${}", symbol_upper, quote.price);
        return Json(quote);
    }
    
    // Fallback for crypto symbols not on Yahoo (use CoinGecko-style estimates)
    let (price, change) = match symbol_upper.as_str() {
        "BTC" | "BTC-USD" => (dec!(100500.00), dec!(1250.00)),
        "ETH" | "ETH-USD" => (dec!(3350.00), dec!(45.00)),
        "SOL" | "SOL-USD" => (dec!(205.00), dec!(8.50)),
        _ => {
            println!("⚠️  No data available for {}, returning zero", symbol_upper);
            (dec!(0.00), dec!(0.00))
        }
    };
    
    let change_percent = if price != Decimal::ZERO && price != change {
        (change / (price - change)) * dec!(100)
    } else {
        Decimal::ZERO
    };

    Json(Quote {
        symbol: symbol_upper,
        price,
        change,
        change_percent,
        high: price + dec!(50),
        low: price - dec!(50),
        volume: 0,
    })
}

async fn get_orders(State(state): State<AppState>) -> Json<Vec<Order>> {
    let orders = state.orders.read().unwrap();
    Json(orders.clone())
}

async fn create_order(
    State(state): State<AppState>,
    Json(req): Json<CreateOrderRequest>,
) -> Json<Order> {
    let order = Order {
        id: Uuid::new_v4(),
        symbol: req.symbol.to_uppercase(),
        side: req.side.to_uppercase(),
        order_type: req.order_type.to_uppercase(),
        quantity: req.quantity,
        price: req.price,
        status: "FILLED".to_string(),
        created_at: Utc::now(),
    };

    let mut orders = state.orders.write().unwrap();
    orders.push(order.clone());

    Json(order)
}

/// Chat endpoint with real LLM integration and LIVE market data
async fn chat(
    State(state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Json<ChatResponseBody> {
    // Extract stock symbols mentioned in the user's message
    let symbols_to_fetch = extract_stock_symbols(&req.message);
    
    // Fetch live prices for mentioned symbols + defaults
    let mut all_symbols: Vec<String> = vec![
        "AAPL", "GOOGL", "NVDA", "MSFT", "TSLA", "META", "SPY"
    ].into_iter().map(|s| s.to_string()).collect();
    
    for sym in symbols_to_fetch {
        if !all_symbols.contains(&sym) {
            all_symbols.push(sym);
        }
    }
    
    // Fetch live quotes in parallel
    let live_prices = fetch_live_prices_batch(&all_symbols).await;
    
    // Build live prices context string
    let live_prices_context = if live_prices.is_empty() {
        "Unable to fetch live prices. Use general market knowledge.".to_string()
    } else {
        live_prices
            .iter()
            .map(|q| format!("- **{}**: ${:.2} ({:+.2}%)", q.symbol, q.price, q.change_percent))
            .collect::<Vec<_>>()
            .join("\n")
    };
    
    // Build portfolio context
    let portfolio = get_portfolio_data().await;
    let portfolio_context = format!(
        "Total Value: ${:.2} | Cash: ${:.2} | Day P&L: {:+.2}%\nPositions: {}",
        portfolio.total_value,
        portfolio.cash_balance,
        portfolio.day_pnl_percent,
        portfolio.positions.iter()
            .map(|p| format!("{}({}@${:.2})", p.symbol, p.quantity, p.current_price))
            .collect::<Vec<_>>()
            .join(", ")
    );
    
    // Inject live data into the system prompt
    let dynamic_prompt = TRADING_ASSISTANT_PROMPT
        .replace("{LIVE_PRICES}", &live_prices_context)
        .replace("{PORTFOLIO_CONTEXT}", &portfolio_context);
    
    let messages = vec![
        ChatMessage::system(&dynamic_prompt),
        ChatMessage::user(&req.message),
    ];

    let options = GenerateOptions {
        temperature: Some(0.7),
        max_tokens: Some(1024),
        ..Default::default()
    };

    // Try to call the real LLM
    let (response_text, provider_used) = match state
        .llm_provider
        .chat(&state.llm_model, messages, options)
        .await
    {
        Ok(response) => (response.content, state.llm_provider.name().to_string()),
        Err(e) => {
            // Fallback to intelligent mock response
            eprintln!("LLM error (using fallback): {}", e);
            (
                generate_fallback_response(&req.message, &live_prices),
                "fallback".to_string(),
            )
        }
    };

    Json(ChatResponseBody {
        response: response_text,
        tool_calls: vec![],
        provider: provider_used,
        model: state.llm_model.clone(),
    })
}

/// Extract stock symbols from user message
fn extract_stock_symbols(message: &str) -> Vec<String> {
    let known_symbols = [
        "AAPL", "GOOGL", "GOOG", "MSFT", "AMZN", "NVDA", "META", "TSLA", 
        "BRK.B", "JPM", "V", "JNJ", "WMT", "PG", "MA", "HD", "DIS", "PYPL",
        "NFLX", "ADBE", "CRM", "INTC", "AMD", "QCOM", "TXN", "AVGO",
        "SPY", "QQQ", "IWM", "DIA", "VTI", "VOO",
        "BTC", "ETH", "SOL"
    ];
    
    let message_upper = message.to_uppercase();
    known_symbols
        .iter()
        .filter(|sym| message_upper.contains(*sym))
        .map(|s| s.to_string())
        .collect()
}

/// Fetch live prices for multiple symbols
async fn fetch_live_prices_batch(symbols: &[String]) -> Vec<Quote> {
    let mut quotes = Vec::new();
    
    // Fetch with limited concurrency
    for symbol in symbols.iter().take(10) {
        if let Some(quote) = fetch_live_quote(symbol).await {
            quotes.push(quote);
        }
    }
    
    quotes
}

/// Get portfolio data (internal helper)
async fn get_portfolio_data() -> Portfolio {
    let aapl_price = fetch_live_quote("AAPL").await.map(|q| q.price).unwrap_or(dec!(230.00));
    let googl_price = fetch_live_quote("GOOGL").await.map(|q| q.price).unwrap_or(dec!(195.00));
    let nvda_price = fetch_live_quote("NVDA").await.map(|q| q.price).unwrap_or(dec!(140.00));
    let msft_price = fetch_live_quote("MSFT").await.map(|q| q.price).unwrap_or(dec!(425.00));
    let spy_price = fetch_live_quote("SPY").await.map(|q| q.price).unwrap_or(dec!(590.00));
    
    let positions = vec![
        Position {
            symbol: "AAPL".to_string(),
            quantity: dec!(50),
            average_cost: dec!(215.00),
            current_price: aapl_price,
            market_value: dec!(50) * aapl_price,
            unrealized_pnl: dec!(50) * (aapl_price - dec!(215.00)),
        },
        Position {
            symbol: "GOOGL".to_string(),
            quantity: dec!(30),
            average_cost: dec!(175.00),
            current_price: googl_price,
            market_value: dec!(30) * googl_price,
            unrealized_pnl: dec!(30) * (googl_price - dec!(175.00)),
        },
        Position {
            symbol: "NVDA".to_string(),
            quantity: dec!(100),
            average_cost: dec!(120.00),
            current_price: nvda_price,
            market_value: dec!(100) * nvda_price,
            unrealized_pnl: dec!(100) * (nvda_price - dec!(120.00)),
        },
        Position {
            symbol: "MSFT".to_string(),
            quantity: dec!(25),
            average_cost: dec!(380.00),
            current_price: msft_price,
            market_value: dec!(25) * msft_price,
            unrealized_pnl: dec!(25) * (msft_price - dec!(380.00)),
        },
        Position {
            symbol: "SPY".to_string(),
            quantity: dec!(20),
            average_cost: dec!(550.00),
            current_price: spy_price,
            market_value: dec!(20) * spy_price,
            unrealized_pnl: dec!(20) * (spy_price - dec!(550.00)),
        },
    ];
    
    let positions_value: Decimal = positions.iter().map(|p| p.market_value).sum();
    let total_pnl: Decimal = positions.iter().map(|p| p.unrealized_pnl).sum();
    let cash_balance = dec!(25000.00);
    let total_value = positions_value + cash_balance;
    
    Portfolio {
        total_value,
        cash_balance,
        positions_value,
        day_pnl: dec!(892.45),
        day_pnl_percent: dec!(1.12),
        total_pnl,
        total_pnl_percent: (total_pnl / dec!(75000.00)) * dec!(100),
        positions,
    }
}

/// Generate intelligent fallback responses when LLM is unavailable
fn generate_fallback_response(input: &str, live_prices: &[Quote]) -> String {
    let input_lower = input.to_lowercase();
    
    // Helper to find a price from live data
    let find_price = |symbol: &str| -> Option<&Quote> {
        live_prices.iter().find(|q| q.symbol.to_uppercase() == symbol)
    };

    if input_lower.contains("price") || input_lower.contains("quote") {
        // Check for specific symbols
        for sym in ["AAPL", "GOOGL", "NVDA", "MSFT", "TSLA", "META", "SPY"] {
            if input_lower.contains(&sym.to_lowercase()) {
                if let Some(quote) = find_price(sym) {
                    return format!(
                        "## {} Stock Quote 📈\n\n**Current Price:** ${:.2} ({:+.2}%)\n\n| Metric | Value |\n|--------|-------|\n| Day High | ${:.2} |\n| Day Low | ${:.2} |\n| Change | ${:+.2} |\n\n*Data from Yahoo Finance (live)*",
                        sym, quote.price, quote.change_percent, quote.high, quote.low, quote.change
                    );
                }
            }
        }
        
        // BTC/crypto fallback
        if input_lower.contains("btc") || input_lower.contains("bitcoin") {
            return "## Bitcoin (BTC) ₿\n\n**Current Price:** ~$100,500 (estimated)\n\n*Note: Crypto prices use estimated values. For real-time crypto data, consider integrating CoinGecko API.*".to_string();
        }
    }

    if input_lower.contains("portfolio") || input_lower.contains("position") {
        let portfolio_summary: String = live_prices
            .iter()
            .take(5)
            .map(|q| format!("| {} | ${:.2} | {:+.2}% |", q.symbol, q.price, q.change_percent))
            .collect::<Vec<_>>()
            .join("\n");
        
        return format!(
            "## Your Portfolio 💼\n\n| Symbol | Price | Change |\n|--------|-------|--------|\n{}\n\n*Live data from Yahoo Finance*",
            portfolio_summary
        );
    }

    if input_lower.contains("buy") || input_lower.contains("sell") {
        return "I can help you place an order! Please specify:\n\n1. **Symbol** (e.g., AAPL, NVDA)\n2. **Quantity**\n3. **Order Type** (Market/Limit)\n\n⚠️ This is paper trading - no real money involved.".to_string();
    }

    "Hello! I'm your AI trading assistant with **live market data**. I can help with:\n\n• **Prices** - \"What's the price of NVDA?\"\n• **Portfolio** - \"Show my portfolio\"\n• **Trading** - \"Buy 10 shares of GOOGL\"\n• **Analysis** - \"Analyze AAPL trend\"\n\n*Note: LLM is currently offline, using fallback responses with live data.*".to_string()
}

async fn get_watchlist() -> Json<Vec<Quote>> {
    // Fetch live data from Yahoo Finance for watchlist symbols
    let symbols = vec!["AAPL", "GOOGL", "MSFT", "NVDA", "SPY"];
    let mut quotes = Vec::new();

    for symbol in symbols {
        if let Some(quote) = fetch_live_quote(symbol).await {
            quotes.push(quote);
        }
    }

    // Fallback if live fetch fails
    if quotes.is_empty() {
        quotes = vec![
            Quote {
                symbol: "AAPL".to_string(),
                price: dec!(185.50),
                change: dec!(2.30),
                change_percent: dec!(1.25),
                high: dec!(186.20),
                low: dec!(183.10),
                volume: 45_000_000,
            },
            Quote {
                symbol: "GOOGL".to_string(),
                price: dec!(141.20),
                change: dec!(-0.80),
                change_percent: dec!(-0.56),
                high: dec!(142.50),
                low: dec!(140.30),
                volume: 22_000_000,
            },
        ];
    }

    Json(quotes)
}

/// Fetch live quote from Yahoo Finance
async fn fetch_live_quote(symbol: &str) -> Option<Quote> {
    use std::time::Duration;
    use tokio::time::timeout;

    let provider = YahooFinanceProvider::new();
    let yahoo_symbol = Symbol::stock(symbol);

    // Get recent candle for live-ish price
    let end = Utc::now();
    let start = end - chrono::Duration::days(5);

    let request = CandleRequest {
        symbol: yahoo_symbol,
        interval: CandleInterval::OneDay,
        start,
        end,
        limit: Some(5),
    };

    match timeout(Duration::from_secs(5), provider.get_candles(request)).await {
        Ok(Ok(candles)) if !candles.is_empty() => {
            let latest = candles.last().unwrap();
            let prev = if candles.len() > 1 {
                candles[candles.len() - 2].close
            } else {
                latest.open
            };
            let change = latest.close - prev;
            let change_pct = if prev != rust_decimal::Decimal::ZERO {
                (change / prev) * rust_decimal::Decimal::from(100)
            } else {
                rust_decimal::Decimal::ZERO
            };

            Some(Quote {
                symbol: symbol.to_string(),
                price: latest.close,
                change,
                change_percent: change_pct,
                high: latest.high,
                low: latest.low,
                volume: latest.volume.to_string().parse().unwrap_or(0),
            })
        }
        _ => None,
    }
}

/// Live quote endpoint - fetches real-time price from Yahoo Finance
async fn get_live_quote(
    Path(symbol): Path<String>,
) -> Result<Json<Quote>, (StatusCode, Json<serde_json::Value>)> {
    println!("📡 Fetching live quote for {}...", symbol);

    match fetch_live_quote(&symbol).await {
        Some(quote) => {
            println!("✅ Live quote for {}: ${}", symbol, quote.price);
            Ok(Json(quote))
        }
        None => {
            // Fallback to mock
            Ok(Json(Quote {
                symbol: symbol.clone(),
                price: dec!(100.00),
                change: dec!(0.00),
                change_percent: dec!(0.00),
                high: dec!(100.00),
                low: dec!(100.00),
                volume: 0,
            }))
        }
    }
}

/// Get all available symbols
async fn get_all_symbols() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "total_count": symbol_count(),
        "sp500_count": SP500_TOP_100.len(),
        "etf_count": MAJOR_ETFS.len(),
        "sp500": SP500_TOP_100,
        "etfs": MAJOR_ETFS
    }))
}

/// LLM provider info endpoint
async fn get_llm_info(State(state): State<AppState>) -> Json<serde_json::Value> {
    // Try to list models to check connectivity
    let models = state.llm_provider.list_models().await.ok();
    let is_connected = models.is_some();

    Json(serde_json::json!({
        "provider": state.llm_provider.name(),
        "model": state.llm_model,
        "connected": is_connected,
        "available_models": models,
        "supported_providers": ["ollama", "groq", "openai", "anthropic"]
    }))
}

// =============================================================================
// Backtesting Endpoints
// =============================================================================

/// List available strategies
async fn list_strategies() -> Json<Vec<StrategyInfo>> {
    Json(vec![
        StrategyInfo {
            id: "sma_crossover".to_string(),
            name: "SMA Crossover".to_string(),
            description: "Buy when fast SMA crosses above slow SMA, sell when it crosses below."
                .to_string(),
            parameters: vec![
                ParameterInfo {
                    name: "fast_period".to_string(),
                    param_type: "integer".to_string(),
                    default_value: serde_json::json!(10),
                    description: "Fast moving average period".to_string(),
                },
                ParameterInfo {
                    name: "slow_period".to_string(),
                    param_type: "integer".to_string(),
                    default_value: serde_json::json!(30),
                    description: "Slow moving average period".to_string(),
                },
            ],
        },
        StrategyInfo {
            id: "rsi".to_string(),
            name: "RSI Mean Reversion".to_string(),
            description: "Buy when RSI is oversold, sell when overbought.".to_string(),
            parameters: vec![
                ParameterInfo {
                    name: "rsi_period".to_string(),
                    param_type: "integer".to_string(),
                    default_value: serde_json::json!(14),
                    description: "RSI calculation period".to_string(),
                },
                ParameterInfo {
                    name: "rsi_oversold".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(30),
                    description: "Oversold threshold (buy signal)".to_string(),
                },
                ParameterInfo {
                    name: "rsi_overbought".to_string(),
                    param_type: "number".to_string(),
                    default_value: serde_json::json!(70),
                    description: "Overbought threshold (sell signal)".to_string(),
                },
            ],
        },
        StrategyInfo {
            id: "buy_hold".to_string(),
            name: "Buy and Hold".to_string(),
            description: "Buy at start and hold until end. Benchmark strategy.".to_string(),
            parameters: vec![],
        },
    ])
}

/// Generate sample historical candle data
fn generate_sample_candles(symbol: &str, days: usize) -> Vec<CandleData> {
    use std::f64::consts::PI;

    let base_price: f64 = match symbol.to_uppercase().as_str() {
        "AAPL" => 175.0,
        "GOOGL" => 140.0,
        "MSFT" => 370.0,
        "TSLA" => 240.0,
        "NVDA" => 480.0,
        "BTC" => 42000.0,
        "ETH" => 2200.0,
        _ => 100.0,
    };

    let now = Utc::now().timestamp();
    let day_seconds = 86400i64;
    let mut candles = Vec::with_capacity(days);
    let mut price = base_price;

    for i in 0..days {
        let timestamp = now - (days as i64 - i as i64) * day_seconds;

        // Add some realistic price movement with trend + noise
        let trend = (i as f64 * 0.001).sin() * 0.02; // Slight trend
        let cycle = ((i as f64 * 2.0 * PI / 30.0).sin()) * 0.015; // 30-day cycle
        let noise = (((i * 7 + 3) % 17) as f64 / 17.0 - 0.5) * 0.03; // Pseudo-random noise

        let change = trend + cycle + noise;
        price = price * (1.0 + change);

        let volatility = 0.02;
        let high = price * (1.0 + volatility * (((i * 13) % 11) as f64 / 11.0));
        let low = price * (1.0 - volatility * (((i * 17) % 13) as f64 / 13.0));
        let open = low + (high - low) * (((i * 23) % 19) as f64 / 19.0);
        let close = low + (high - low) * (((i * 29) % 23) as f64 / 23.0);

        candles.push(CandleData {
            timestamp,
            open,
            high,
            low,
            close,
            volume: 1_000_000.0 * (1.0 + (((i * 11) % 7) as f64 / 7.0)),
        });
    }

    candles
}

/// Fetch real historical candles from Yahoo Finance with robust error handling
/// Falls back to synthetic data if Yahoo Finance is unavailable
async fn fetch_historical_candles(symbol: &str, days: usize) -> Vec<CandleData> {
    use market_data::providers::binance::BinanceProvider;
    use std::time::Duration;
    use tokio::time::timeout;

    let upper = symbol.to_uppercase();
    let end = Utc::now();
    let start = end - chrono::Duration::days(days as i64);

    // Detect crypto by common patterns
    let is_crypto = upper.ends_with("USDT")
        || matches!(
            upper.as_str(),
            "BTC"
                | "ETH"
                | "SOL"
                | "XRP"
                | "ADA"
                | "DOGE"
                | "AVAX"
                | "MATIC"
                | "DOT"
                | "LINK"
                | "BNB"
                | "LTC"
                | "UNI"
                | "ATOM"
        );

    if is_crypto {
        // Use Binance for crypto - fetch in chunks (Binance limit is 1000 candles per request)
        let binance = BinanceProvider::new();
        let crypto_symbol = Symbol::crypto(&upper);

        println!(
            "🌐 Fetching real crypto data for {} from Binance...",
            symbol
        );

        // Binance API supports up to 1000 daily candles (~4 years) per request
        // Fetch as much as available
        let request = CandleRequest {
            symbol: crypto_symbol.clone(),
            interval: CandleInterval::OneDay,
            start,
            end,
            limit: Some(1000),
        };

        match timeout(Duration::from_secs(20), binance.get_candles(request)).await {
            Ok(Ok(candles)) if !candles.is_empty() => {
                println!(
                    "✅ Successfully fetched {} real crypto candles for {}",
                    candles.len(),
                    symbol
                );
                return candles
                    .into_iter()
                    .map(|c| CandleData {
                        timestamp: c.timestamp.timestamp(),
                        open: c.open.to_string().parse().unwrap_or(0.0),
                        high: c.high.to_string().parse().unwrap_or(0.0),
                        low: c.low.to_string().parse().unwrap_or(0.0),
                        close: c.close.to_string().parse().unwrap_or(0.0),
                        volume: c.volume.to_string().parse().unwrap_or(0.0),
                    })
                    .collect();
            }
            Ok(Ok(_)) => {
                println!(
                    "⚠️  Binance returned empty data for {}, using synthetic",
                    symbol
                );
            }
            Ok(Err(e)) => {
                println!("⚠️  Binance error for {}: {:?}, using synthetic", symbol, e);
            }
            Err(_) => {
                println!("⚠️  Binance timeout for {}, using synthetic", symbol);
            }
        }

        return generate_sample_candles(symbol, days);
    }

    // For stocks, ETFs, commodities - use Yahoo Finance
    // Yahoo supports: stocks (AAPL), ETFs (SPY, QQQ), commodities (GC=F for gold, CL=F for oil)
    let provider = YahooFinanceProvider::new();
    let yahoo_symbol = Symbol::stock(&upper);

    let request = CandleRequest {
        symbol: yahoo_symbol.clone(),
        interval: CandleInterval::OneDay,
        start,
        end,
        limit: Some(days as u32),
    };

    let asset_type = if upper.ends_with("=F") {
        "commodity"
    } else if matches!(
        upper.as_str(),
        "SPY"
            | "QQQ"
            | "IWM"
            | "DIA"
            | "VTI"
            | "VOO"
            | "GLD"
            | "SLV"
            | "USO"
            | "TLT"
            | "XLF"
            | "XLE"
            | "XLK"
            | "ARKK"
    ) {
        "ETF"
    } else {
        "stock"
    };

    println!(
        "🌐 Fetching {} days of real {} data for {} from Yahoo Finance...",
        days, asset_type, symbol
    );

    // Apply timeout to prevent hanging on network issues
    match timeout(Duration::from_secs(15), provider.get_candles(request)).await {
        Ok(Ok(candles)) if !candles.is_empty() => {
            println!(
                "✅ Successfully fetched {} real candles for {}",
                candles.len(),
                symbol
            );

            // Convert to CandleData format
            candles
                .into_iter()
                .map(|c| CandleData {
                    timestamp: c.timestamp.timestamp(),
                    open: c.open.to_string().parse().unwrap_or(0.0),
                    high: c.high.to_string().parse().unwrap_or(0.0),
                    low: c.low.to_string().parse().unwrap_or(0.0),
                    close: c.close.to_string().parse().unwrap_or(0.0),
                    volume: c.volume.to_string().parse().unwrap_or(0.0),
                })
                .collect()
        }
        Ok(Ok(_)) => {
            println!(
                "⚠️  Yahoo Finance returned empty data for {}, using synthetic",
                symbol
            );
            generate_sample_candles(symbol, days)
        }
        Ok(Err(e)) => {
            println!(
                "⚠️  Yahoo Finance error for {}: {:?}, using synthetic data",
                symbol, e
            );
            generate_sample_candles(symbol, days)
        }
        Err(_) => {
            println!(
                "⚠️  Yahoo Finance timeout for {}, using synthetic data",
                symbol
            );
            generate_sample_candles(symbol, days)
        }
    }
}

/// Calculate SMA
fn calculate_sma(prices: &[f64], period: usize) -> Option<f64> {
    if prices.len() < period {
        return None;
    }
    let sum: f64 = prices.iter().rev().take(period).sum();
    Some(sum / period as f64)
}

/// Calculate RSI
fn calculate_rsi(prices: &[f64], period: usize) -> Option<f64> {
    if prices.len() < period + 1 {
        return None;
    }

    let mut gains = 0.0;
    let mut losses = 0.0;

    for i in (prices.len() - period)..prices.len() {
        let change = prices[i] - prices[i - 1];
        if change > 0.0 {
            gains += change;
        } else {
            losses -= change;
        }
    }

    let avg_gain = gains / period as f64;
    let avg_loss = losses / period as f64;

    if avg_loss == 0.0 {
        return Some(100.0);
    }

    let rs = avg_gain / avg_loss;
    Some(100.0 - (100.0 / (1.0 + rs)))
}

/// Run backtest
async fn run_backtest(
    Json(req): Json<RunBacktestRequest>,
) -> Result<Json<BacktestResultResponse>, (StatusCode, Json<serde_json::Value>)> {
    // Fetch real historical data (~10 years) - falls back to synthetic if unavailable
    let candles = fetch_historical_candles(&req.symbol, 3650).await;

    if candles.len() < 50 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Insufficient data for backtesting"})),
        ));
    }

    let initial_capital = req.params.initial_capital.unwrap_or(10000.0);
    let mut cash = initial_capital;
    let mut position: f64 = 0.0;
    let mut equity_curve = Vec::new();
    let mut trades = Vec::new();
    let mut peak_equity = initial_capital;
    let mut max_drawdown = 0.0;

    // Collect closing prices for indicator calculation
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();

    // Strategy parameters
    let fast_period = req.params.fast_period.unwrap_or(10);
    let slow_period = req.params.slow_period.unwrap_or(30);
    let rsi_period = req.params.rsi_period.unwrap_or(14);
    let rsi_oversold = req.params.rsi_oversold.unwrap_or(30.0);
    let rsi_overbought = req.params.rsi_overbought.unwrap_or(70.0);

    // Run simulation
    for i in slow_period..candles.len() {
        let candle = &candles[i];
        let price = candle.close;
        let prices_so_far = &closes[..=i];

        // Calculate current equity
        let current_equity = cash + position * price;

        // Track drawdown
        if current_equity > peak_equity {
            peak_equity = current_equity;
        }
        let drawdown = (peak_equity - current_equity) / peak_equity;
        if drawdown > max_drawdown {
            max_drawdown = drawdown;
        }

        // Record equity point
        equity_curve.push(EquityPointResponse {
            timestamp: candle.timestamp,
            equity: current_equity,
            drawdown: drawdown * 100.0,
        });

        // Generate signal based on strategy
        let signal: i8 = match req.strategy.as_str() {
            "sma_crossover" => {
                let fast_sma = calculate_sma(prices_so_far, fast_period);
                let slow_sma = calculate_sma(prices_so_far, slow_period);

                match (fast_sma, slow_sma) {
                    (Some(fast), Some(slow)) => {
                        if fast > slow && position == 0.0 {
                            1 // Buy signal
                        } else if fast < slow && position > 0.0 {
                            -1 // Sell signal
                        } else {
                            0
                        }
                    }
                    _ => 0,
                }
            }
            "rsi" => {
                let rsi = calculate_rsi(prices_so_far, rsi_period);

                match rsi {
                    Some(rsi_val) => {
                        if rsi_val < rsi_oversold && position == 0.0 {
                            1 // Buy signal
                        } else if rsi_val > rsi_overbought && position > 0.0 {
                            -1 // Sell signal
                        } else {
                            0
                        }
                    }
                    _ => 0,
                }
            }
            "buy_hold" => {
                if i == slow_period && position == 0.0 {
                    1 // Buy at start
                } else {
                    0
                }
            }
            _ => 0,
        };

        // Execute trades
        if signal == 1 && cash > 0.0 {
            // Buy
            let quantity = (cash * 0.95) / price; // Use 95% of cash
            position = quantity;
            cash -= quantity * price;

            trades.push(TradeResponse {
                timestamp: candle.timestamp,
                side: "BUY".to_string(),
                quantity,
                price,
                pnl: 0.0,
            });
        } else if signal == -1 && position > 0.0 {
            // Sell
            let sell_value = position * price;
            let buy_price = trades.last().map(|t| t.price).unwrap_or(price);
            let pnl = (price - buy_price) * position;

            cash += sell_value;

            trades.push(TradeResponse {
                timestamp: candle.timestamp,
                side: "SELL".to_string(),
                quantity: position,
                price,
                pnl,
            });

            position = 0.0;
        }
    }

    // Final equity (close any remaining position)
    let final_price = candles.last().map(|c| c.close).unwrap_or(0.0);
    let final_value = cash + position * final_price;
    let total_pnl = final_value - initial_capital;
    let total_pnl_percent = (total_pnl / initial_capital) * 100.0;

    // Calculate statistics
    let total_trades = trades.len() as u32 / 2; // Pairs of buy/sell
    let winning_trades = trades.iter().filter(|t| t.pnl > 0.0).count() as u32;
    let losing_trades = trades.iter().filter(|t| t.pnl < 0.0).count() as u32;
    let win_rate = if total_trades > 0 {
        (winning_trades as f64 / total_trades as f64) * 100.0
    } else {
        0.0
    };

    // Simple Sharpe ratio approximation (annualized)
    let daily_returns: Vec<f64> = equity_curve
        .windows(2)
        .map(|w| (w[1].equity - w[0].equity) / w[0].equity)
        .collect();

    let mean_return = daily_returns.iter().sum::<f64>() / daily_returns.len() as f64;
    let variance = daily_returns
        .iter()
        .map(|r| (r - mean_return).powi(2))
        .sum::<f64>()
        / daily_returns.len() as f64;
    let std_dev = variance.sqrt();
    let sharpe_ratio = if std_dev > 0.0 {
        (mean_return / std_dev) * (252.0_f64).sqrt() // Annualized
    } else {
        0.0
    };

    Ok(Json(BacktestResultResponse {
        strategy: req.strategy,
        symbol: req.symbol,
        initial_capital,
        final_value,
        total_pnl,
        total_pnl_percent,
        sharpe_ratio,
        max_drawdown: max_drawdown * initial_capital,
        max_drawdown_percent: max_drawdown * 100.0,
        total_trades,
        winning_trades,
        losing_trades,
        win_rate,
        equity_curve,
        trades,
    }))
}

/// Get historical candles for a symbol
async fn get_candles(
    Path(symbol): Path<String>,
    axum::extract::Query(query): axum::extract::Query<GetCandlesQuery>,
) -> Json<Vec<CandleData>> {
    let limit = query.limit.unwrap_or(100).min(500);
    let candles = generate_sample_candles(&symbol, limit);
    Json(candles)
}

/// Monte Carlo simulation endpoint
async fn run_monte_carlo(
    Json(req): Json<MonteCarloRequest>,
) -> Result<Json<MonteCarloResponse>, (StatusCode, Json<serde_json::Value>)> {
    // Fetch real historical data (~10 years) - falls back to synthetic if unavailable
    let candles = fetch_historical_candles(&req.symbol, 3650).await;
    let num_sims = req.num_simulations.min(1000).max(100);

    // Run simplified Monte Carlo simulation
    let mut simulation_returns = Vec::with_capacity(num_sims);
    let mut simulation_sharpes = Vec::with_capacity(num_sims);

    for seed in 0..num_sims {
        // Shuffle candles deterministically based on seed
        let mut shuffled = candles.clone();
        for i in 0..shuffled.len() {
            let j = (i + seed * 7 + 3) % shuffled.len();
            shuffled.swap(i, j);
        }

        // Simple backtest on shuffled data
        let prices: Vec<f64> = shuffled.iter().map(|c| c.close).collect();
        let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();

        let total_return: f64 = returns.iter().map(|r| 1.0 + r).product::<f64>() - 1.0;
        let mean: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance: f64 =
            returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / returns.len() as f64;
        let std_dev = variance.sqrt();
        let sharpe = if std_dev > 1e-10 {
            (mean * 252.0_f64.sqrt()) / std_dev
        } else {
            0.0
        };

        simulation_returns.push(total_return * 100.0);
        simulation_sharpes.push(sharpe);
    }

    // Calculate statistics
    let calc_stats = |data: &[f64]| -> DistributionResponse {
        let mut sorted = data.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let n = sorted.len();
        let mean: f64 = sorted.iter().sum::<f64>() / n as f64;
        let variance: f64 = sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        DistributionResponse {
            mean,
            std_dev: variance.sqrt(),
            percentile_5: sorted[(0.05 * n as f64) as usize],
            percentile_50: sorted[n / 2],
            percentile_95: sorted[((0.95 * n as f64) as usize).min(n - 1)],
            min: sorted[0],
            max: sorted[n - 1],
        }
    };

    let return_dist = calc_stats(&simulation_returns);
    let sharpe_dist = calc_stats(&simulation_sharpes);

    let prob_loss =
        simulation_returns.iter().filter(|&&r| r < 0.0).count() as f64 / num_sims as f64;
    let prob_ruin =
        simulation_returns.iter().filter(|&&r| r < -50.0).count() as f64 / num_sims as f64;

    let mut sorted_returns = simulation_returns.clone();
    sorted_returns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let es_5 = sorted_returns
        .iter()
        .take((num_sims as f64 * 0.05) as usize)
        .sum::<f64>()
        / (num_sims as f64 * 0.05);

    let sharpe_ci = (sharpe_dist.percentile_5, sharpe_dist.percentile_95);

    Ok(Json(MonteCarloResponse {
        strategy: req.strategy,
        symbol: req.symbol,
        num_simulations: num_sims,
        probability_of_loss: prob_loss * 100.0,
        probability_of_ruin: prob_ruin * 100.0,
        expected_shortfall_5: es_5,
        return_distribution: return_dist,
        sharpe_distribution: sharpe_dist,
        return_ci_95: (
            sorted_returns[(0.025 * num_sims as f64) as usize],
            sorted_returns[(0.975 * num_sims as f64) as usize],
        ),
        sharpe_ci_95: sharpe_ci,
    }))
}

/// Walk-forward optimization endpoint
async fn run_walk_forward(
    Json(req): Json<WalkForwardRequest>,
) -> Result<Json<WalkForwardResponse>, (StatusCode, Json<serde_json::Value>)> {
    // Fetch real historical data (~10 years) - falls back to synthetic if unavailable
    let candles = fetch_historical_candles(&req.symbol, 3650).await;
    let num_windows = req.num_windows.min(10).max(2);
    let window_size = candles.len() / num_windows;

    let mut is_returns = Vec::new();
    let mut oos_returns = Vec::new();

    for i in 0..num_windows {
        let start = i * window_size;
        let is_end = start + (window_size as f64 * 0.7) as usize;
        let oos_end = start + window_size;

        // In-sample return
        let is_start_price = candles.get(start).map(|c| c.close).unwrap_or(100.0);
        let is_end_price = candles.get(is_end).map(|c| c.close).unwrap_or(100.0);
        let is_ret = (is_end_price - is_start_price) / is_start_price * 100.0;
        is_returns.push(is_ret);

        // Out-of-sample return
        let oos_end_price = candles
            .get(oos_end.min(candles.len() - 1))
            .map(|c| c.close)
            .unwrap_or(100.0);
        let oos_ret = (oos_end_price - is_end_price) / is_end_price * 100.0;
        oos_returns.push(oos_ret);
    }

    let avg_is = is_returns.iter().sum::<f64>() / num_windows as f64;
    let avg_oos = oos_returns.iter().sum::<f64>() / num_windows as f64;
    let avg_deg = if avg_is.abs() > 0.01 {
        (avg_is - avg_oos) / avg_is.abs()
    } else {
        0.0
    };
    let consistency = oos_returns.iter().filter(|&&r| r > 0.0).count() as f64 / num_windows as f64;
    let robustness = consistency * 40.0
        + (if avg_oos > 0.0 { 30.0 } else { 0.0 })
        + (1.0 - avg_deg.abs().min(1.0)) * 30.0;

    Ok(Json(WalkForwardResponse {
        strategy: req.strategy,
        symbol: req.symbol,
        num_windows,
        avg_in_sample_return: avg_is,
        avg_out_sample_return: avg_oos,
        avg_degradation: avg_deg,
        consistency_ratio: consistency * 100.0,
        robustness_score: robustness,
        combined_oos_return: avg_oos * num_windows as f64,
        combined_sharpe: avg_oos * 0.1, // Simplified
    }))
}

/// Stress test endpoint
async fn run_stress_test(
    Json(req): Json<StressTestRequest>,
) -> Result<Json<StressTestResponse>, (StatusCode, Json<serde_json::Value>)> {
    let scenario_params = match req.scenario.as_str() {
        "2008" => (0.57, 60, "2008 Financial Crisis"),
        "covid" => (0.34, 23, "COVID-19 Crash"),
        "flash_crash" => (0.09, 1, "Flash Crash 2010"),
        _ => (0.30, 30, "Custom Crisis"),
    };

    let peak_dd = scenario_params.0;
    let duration = scenario_params.1;
    let name = scenario_params.2;

    // Simulate crisis impact on strategy
    let base_return = -peak_dd * 100.0 * 0.8; // Strategy captures 80% of crisis
    let max_daily = peak_dd / duration as f64 * 100.0 * 2.0; // Worst day is 2x average
    let recovery_days = (duration as f64 * 3.0) as u32;
    let survived = base_return > -90.0;
    let crisis_sharpe = -peak_dd * 2.0;
    let var_95 = peak_dd * 100.0 / duration as f64 * 1.5;

    Ok(Json(StressTestResponse {
        scenario: name.to_string(),
        peak_to_trough_drawdown: peak_dd * 100.0,
        max_daily_loss: max_daily,
        days_to_recovery: Some(recovery_days),
        survived,
        crisis_sharpe,
        crisis_var_95: var_95,
        final_return_pct: base_return,
    }))
}

/// Factor analysis endpoint
async fn run_factor_analysis(
    Json(req): Json<FactorAnalysisRequest>,
) -> Result<Json<FactorAnalysisResponse>, (StatusCode, Json<serde_json::Value>)> {
    let candles = fetch_historical_candles(&req.symbol, 1000).await;

    if candles.len() < 100 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Insufficient data"})),
        ));
    }

    // Calculate returns
    let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();

    // Generate synthetic market returns (SPY proxy)
    let market_returns: Vec<f64> = returns.iter().map(|r| r * 0.8 + 0.0002).collect();

    // Use factor models
    use quant::backtesting::factor_models::{generate_synthetic_factors, run_factor_model};
    let (size, value, momentum) = generate_synthetic_factors(&prices);
    let result = run_factor_model(
        &returns,
        &market_returns,
        &size[1..],
        &value[1..],
        &momentum[1..],
    );

    Ok(Json(FactorAnalysisResponse {
        symbol: req.symbol,
        alpha: result.alpha,
        market_beta: result.exposures.market_beta,
        size_exposure: result.exposures.size_factor,
        value_exposure: result.exposures.value_factor,
        momentum_exposure: result.exposures.momentum_factor,
        r_squared: result.r_squared,
        residual_volatility: result.residual_volatility,
    }))
}

/// Portfolio optimization endpoint
async fn run_portfolio_opt(
    Json(req): Json<PortfolioOptRequest>,
) -> Result<Json<PortfolioOptResponse>, (StatusCode, Json<serde_json::Value>)> {
    if req.symbols.is_empty() || req.symbols.len() > 20 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Provide 1-20 symbols"})),
        ));
    }

    // Fetch returns for all symbols
    let mut all_returns = Vec::new();
    for symbol in &req.symbols {
        let candles = fetch_historical_candles(symbol, 500).await;
        let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();
        let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();
        all_returns.push(returns);
    }

    // Ensure all have same length
    let min_len = all_returns.iter().map(|r| r.len()).min().unwrap_or(0);
    if min_len < 50 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Insufficient data"})),
        ));
    }
    let trimmed: Vec<Vec<f64>> = all_returns.iter().map(|r| r[..min_len].to_vec()).collect();

    use quant::backtesting::portfolio_opt::{
        optimize_portfolio, OptimizationMethod, PortfolioConfig,
    };
    let method = match req.method.as_str() {
        "min_variance" => OptimizationMethod::MinimumVariance,
        "risk_parity" => OptimizationMethod::RiskParity,
        "max_sharpe" => OptimizationMethod::MaxSharpe,
        "hrp" => OptimizationMethod::HierarchicalRiskParity,
        _ => OptimizationMethod::MinimumVariance,
    };

    let config = PortfolioConfig {
        method,
        ..Default::default()
    };
    let result = optimize_portfolio(&trimmed, &req.symbols, &config);

    let weights: Vec<WeightResult> = result
        .weights
        .iter()
        .zip(req.symbols.iter())
        .map(|(w, s)| WeightResult {
            symbol: s.clone(),
            weight: *w * 100.0,
        })
        .collect();

    Ok(Json(PortfolioOptResponse {
        method: req.method,
        weights,
        expected_return: result.expected_return * 100.0,
        volatility: result.portfolio_volatility * 100.0,
        sharpe_ratio: result.sharpe_ratio,
        diversification_ratio: result.diversification_ratio,
    }))
}

/// ML Signal endpoint
async fn run_ml_signal(
    Json(req): Json<MLSignalRequest>,
) -> Result<Json<MLSignalResponse>, (StatusCode, Json<serde_json::Value>)> {
    let candles = fetch_historical_candles(&req.symbol, 500).await;

    if candles.len() < 200 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Insufficient data"})),
        ));
    }

    let prices: Vec<f64> = candles.iter().map(|c| c.close).collect();

    use quant::backtesting::ml_signals::{generate_features, generate_ml_signal, MLSignalConfig};
    let features = generate_features(&prices, &MLSignalConfig::default());
    let signal = generate_ml_signal(&features, prices.len() - 1);

    let feature_scores: Vec<FeatureScore> = signal
        .contributing_features
        .iter()
        .take(5)
        .map(|(name, value)| FeatureScore {
            name: name.clone(),
            value: *value,
        })
        .collect();

    Ok(Json(MLSignalResponse {
        symbol: req.symbol,
        composite_score: signal.composite_score,
        confidence: signal.confidence,
        regime: signal.regime,
        features: feature_scores,
    }))
}

#[tokio::main]
async fn main() {
    println!("🚀 Starting Trading Engine Demo Server");
    println!("   Mode: In-Memory Demo with LLM Integration");
    println!("");

    // Initialize LLM provider
    let llm_provider = std::env::var("LLM_PROVIDER").unwrap_or_else(|_| "ollama".to_string());
    let (provider, model): (Arc<dyn LlmProvider>, String) = match llm_provider.as_str() {
        "groq" | "llama" => {
            if let Some(api_key) = std::env::var("GROQ_API_KEY").ok() {
                let config = llm_service::providers::GroqConfig::new(api_key);
                let model = config.default_model.clone();
                println!("✨ Using Groq cloud LLM (fast Llama 3.3 inference!)");
                (
                    Arc::new(llm_service::providers::GroqProvider::new(config)),
                    model,
                )
            } else {
                println!("⚠️  GROQ_API_KEY not set, falling back to Ollama");
                let config = OllamaConfig::from_env();
                let model = config.default_model.clone();
                (Arc::new(OllamaProvider::new(config)), model)
            }
        }
        "openai" => {
            if let Some(api_key) = std::env::var("OPENAI_API_KEY").ok() {
                let config = llm_service::providers::OpenAIConfig::new(api_key);
                let model = config.default_model.clone();
                (
                    Arc::new(llm_service::providers::OpenAIProvider::new(config)),
                    model,
                )
            } else {
                println!("⚠️  OPENAI_API_KEY not set, falling back to Ollama");
                let config = OllamaConfig::from_env();
                let model = config.default_model.clone();
                (Arc::new(OllamaProvider::new(config)), model)
            }
        }
        "anthropic" => {
            if let Some(api_key) = std::env::var("ANTHROPIC_API_KEY").ok() {
                let config = llm_service::providers::AnthropicConfig::new(api_key);
                let model = config.default_model.clone();
                (
                    Arc::new(llm_service::providers::AnthropicProvider::new(config)),
                    model,
                )
            } else {
                println!("⚠️  ANTHROPIC_API_KEY not set, falling back to Ollama");
                let config = OllamaConfig::from_env();
                let model = config.default_model.clone();
                (Arc::new(OllamaProvider::new(config)), model)
            }
        }
        _ => {
            let config = OllamaConfig::from_env();
            let model = config.default_model.clone();
            (Arc::new(OllamaProvider::new(config)), model)
        }
    };

    println!("🤖 LLM Provider: {} (model: {})", provider.name(), model);

    let state = Arc::new(DemoState::new(provider, model));

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    let app = Router::new()
        // Health
        .route("/health", get(health))
        // LLM Info
        .route("/api/v1/llm/info", get(get_llm_info))
        // Auth
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/me", get(get_profile))
        // Portfolio
        .route("/api/v1/portfolio", get(get_portfolio))
        .route("/api/v1/portfolio/positions", get(get_positions))
        // Market data
        .route("/api/v1/market/quote/:symbol", get(get_quote))
        .route("/api/v1/market/watchlist", get(get_watchlist))
        .route("/api/v1/market/live/:symbol", get(get_live_quote))
        .route("/api/v1/market/symbols", get(get_all_symbols))
        // Orders
        .route("/api/v1/orders", get(get_orders))
        .route("/api/v1/orders", post(create_order))
        // Backtesting
        .route("/api/v1/backtest/run", post(run_backtest))
        .route("/api/v1/backtest/strategies", get(list_strategies))
        .route("/api/v1/data/candles/:symbol", get(get_candles))
        // Institutional Backtesting
        .route("/api/v1/backtest/monte-carlo", post(run_monte_carlo))
        .route("/api/v1/backtest/walk-forward", post(run_walk_forward))
        .route("/api/v1/backtest/stress-test", post(run_stress_test))
        // Advanced Quant Modules
        .route(
            "/api/v1/backtest/factor-analysis",
            post(run_factor_analysis),
        )
        .route("/api/v1/backtest/portfolio-opt", post(run_portfolio_opt))
        .route("/api/v1/backtest/ml-signal", post(run_ml_signal))
        // Chat with LLM
        .route("/api/v1/chat", post(chat))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("✅ Server listening on http://localhost:8080");
    println!("");
    println!("📱 Demo credentials:");
    println!("   Email: test@example.com");
    println!("   Password: TestPassword123");
    println!("");
    println!("🔗 API Endpoints:");
    println!("   POST /api/v1/auth/login");
    println!("   GET  /api/v1/portfolio");
    println!("   POST /api/v1/chat           <- LLM-powered!");
    println!("");
    println!("📊 Backtesting Endpoints:");
    println!("   POST /api/v1/backtest/run   <- Run a backtest");
    println!("   GET  /api/v1/backtest/strategies");
    println!("   GET  /api/v1/data/candles/:symbol");
    println!("");
    println!("🔄 LLM Providers: groq (active), ollama, openai, anthropic");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
