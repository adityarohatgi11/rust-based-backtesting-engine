//! Market data tools

use super::ToolResult;
use serde_json::Value;

/// Get quote for a symbol
pub async fn get_quote(symbol: &str) -> ToolResult {
    // This would call the market data service
    // For now, return mock data
    ToolResult::success(serde_json::json!({
        "symbol": symbol.to_uppercase(),
        "price": 150.25,
        "change": 2.35,
        "change_percent": 1.59,
        "bid": 150.20,
        "ask": 150.30,
        "volume": 12500000,
        "market_cap": "2.5T",
        "day_high": 152.00,
        "day_low": 148.50
    }))
}

/// Analyze a stock
pub async fn analyze_stock(symbol: &str) -> ToolResult {
    ToolResult::success(serde_json::json!({
        "symbol": symbol.to_uppercase(),
        "trend": "bullish",
        "support": 145.00,
        "resistance": 155.00,
        "rsi": 58.5,
        "moving_averages": {
            "sma_20": 148.50,
            "sma_50": 145.20,
            "sma_200": 140.00
        },
        "recommendation": "The stock is showing bullish momentum with RSI at healthy levels. \
            Trading above key moving averages suggests continued uptrend potential. \
            Watch for resistance at $155."
    }))
}

/// Get market news
pub async fn get_market_news(symbol: Option<&str>) -> ToolResult {
    let news = vec![
        serde_json::json!({
            "title": "Markets rally on positive economic data",
            "source": "Reuters",
            "time": "2 hours ago",
            "sentiment": "positive"
        }),
        serde_json::json!({
            "title": "Fed signals steady rates for near term",
            "source": "Bloomberg",
            "time": "4 hours ago",
            "sentiment": "neutral"
        }),
        serde_json::json!({
            "title": "Tech sector leads gains",
            "source": "CNBC",
            "time": "5 hours ago",
            "sentiment": "positive"
        }),
    ];

    ToolResult::success(serde_json::json!({
        "symbol": symbol.map(|s| s.to_uppercase()),
        "articles": news
    }))
}
