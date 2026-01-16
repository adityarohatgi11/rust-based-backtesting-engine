//! Market data API routes

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use common::types::asset::Symbol;
use common::types::market::CandleInterval;
use market_data::{CandleRequest, MarketDataService};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/quote/:symbol", get(get_quote))
        .route("/quotes", get(get_quotes))
        .route("/orderbook/:symbol", get(get_orderbook))
        .route("/candles/:symbol", get(get_candles))
}

/// Quote response
#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    pub symbol: String,
    pub bid: String,
    pub ask: String,
    pub last_price: String,
    pub volume: String,
    pub spread: String,
    pub source: String,
    pub timestamp: String,
}

/// Orderbook response
#[derive(Debug, Serialize)]
pub struct OrderbookResponse {
    pub symbol: String,
    pub bids: Vec<LevelResponse>,
    pub asks: Vec<LevelResponse>,
    pub spread: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
pub struct LevelResponse {
    pub price: String,
    pub quantity: String,
}

/// Candle response
#[derive(Debug, Serialize)]
pub struct CandleResponse {
    pub open: String,
    pub high: String,
    pub low: String,
    pub close: String,
    pub volume: String,
    pub timestamp: String,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// Query params for quotes
#[derive(Debug, Deserialize)]
pub struct QuotesQuery {
    pub symbols: String, // Comma-separated
}

/// Query params for candles
#[derive(Debug, Deserialize)]
pub struct CandlesQuery {
    pub interval: Option<String>,
    pub limit: Option<u32>,
}

/// Get quote for a symbol
async fn get_quote(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<QuoteResponse>, (StatusCode, Json<ErrorResponse>)> {
    let symbol_parsed = parse_symbol(&symbol);
    
    let quote = state
        .market_data
        .get_quote(&symbol_parsed)
        .await
        .map_err(|e| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "QUOTE_NOT_FOUND".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    Ok(Json(QuoteResponse {
        symbol: quote.symbol.ticker,
        bid: quote.bid.to_string(),
        ask: quote.ask.to_string(),
        last_price: quote.last_price.to_string(),
        volume: quote.volume.to_string(),
        spread: quote.spread().to_string(),
        source: quote.source,
        timestamp: quote.timestamp.to_rfc3339(),
    }))
}

/// Get quotes for multiple symbols
async fn get_quotes(
    State(state): State<AppState>,
    Query(query): Query<QuotesQuery>,
) -> Result<Json<Vec<QuoteResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let symbols: Vec<Symbol> = query
        .symbols
        .split(',')
        .map(|s| parse_symbol(s.trim()))
        .collect();

    let results = state.market_data.get_quotes(&symbols).await;

    let quotes: Vec<QuoteResponse> = results
        .into_iter()
        .filter_map(|r| r.ok())
        .map(|q| QuoteResponse {
            symbol: q.symbol.ticker,
            bid: q.bid.to_string(),
            ask: q.ask.to_string(),
            last_price: q.last_price.to_string(),
            volume: q.volume.to_string(),
            spread: q.spread().to_string(),
            source: q.source,
            timestamp: q.timestamp.to_rfc3339(),
        })
        .collect();

    Ok(Json(quotes))
}

/// Get orderbook for a symbol
async fn get_orderbook(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<OrderbookResponse>, (StatusCode, Json<ErrorResponse>)> {
    let symbol_parsed = parse_symbol(&symbol);

    let book = state
        .market_data
        .get_orderbook(&symbol_parsed, 20)
        .await
        .map_err(|e| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "ORDERBOOK_NOT_FOUND".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    Ok(Json(OrderbookResponse {
        symbol: book.symbol.ticker,
        bids: book
            .bids
            .into_iter()
            .map(|l| LevelResponse {
                price: l.price.to_string(),
                quantity: l.quantity.to_string(),
            })
            .collect(),
        asks: book
            .asks
            .into_iter()
            .map(|l| LevelResponse {
                price: l.price.to_string(),
                quantity: l.quantity.to_string(),
            })
            .collect(),
        spread: book.spread().map(|s| s.to_string()),
        timestamp: book.timestamp.to_rfc3339(),
    }))
}

/// Get candles for a symbol
async fn get_candles(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(query): Query<CandlesQuery>,
) -> Result<Json<Vec<CandleResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let symbol_parsed = parse_symbol(&symbol);

    let interval = match query.interval.as_deref() {
        Some("1m") => CandleInterval::OneMinute,
        Some("5m") => CandleInterval::FiveMinutes,
        Some("15m") => CandleInterval::FifteenMinutes,
        Some("1h") => CandleInterval::OneHour,
        Some("4h") => CandleInterval::FourHours,
        Some("1w") => CandleInterval::OneWeek,
        _ => CandleInterval::OneDay,
    };

    let limit = query.limit.unwrap_or(100).min(500);
    let end = Utc::now();
    let start = end - Duration::days(limit as i64);

    let candles = state
        .market_data
        .get_candles(CandleRequest {
            symbol: symbol_parsed,
            interval,
            start,
            end,
            limit: Some(limit),
        })
        .await
        .map_err(|e| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "CANDLES_NOT_FOUND".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    Ok(Json(
        candles
            .into_iter()
            .map(|c| CandleResponse {
                open: c.open.to_string(),
                high: c.high.to_string(),
                low: c.low.to_string(),
                close: c.close.to_string(),
                volume: c.volume.to_string(),
                timestamp: c.timestamp.to_rfc3339(),
            })
            .collect(),
    ))
}

/// Parse symbol string into Symbol struct
fn parse_symbol(s: &str) -> Symbol {
    let upper = s.to_uppercase();
    
    // Check for known crypto symbols
    let crypto_symbols = ["BTC", "ETH", "SOL", "DOGE", "XRP", "ADA", "DOT", "AVAX", "MATIC", "LINK"];
    
    if crypto_symbols.contains(&upper.as_str()) {
        Symbol::crypto(&upper)
    } else {
        Symbol::stock(&upper)
    }
}
