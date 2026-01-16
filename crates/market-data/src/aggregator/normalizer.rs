//! Data normalization across providers

use common::types::asset::Symbol;
use common::types::market::Quote;

/// Normalize symbol format across providers
pub fn normalize_symbol(symbol: &str) -> String {
    symbol
        .to_uppercase()
        .replace("-", "")
        .replace("/", "")
        .trim()
        .to_string()
}

/// Validate quote data
pub fn validate_quote(quote: &Quote) -> bool {
    // Basic validation
    !quote.bid.is_zero()
        && !quote.ask.is_zero()
        && quote.bid <= quote.ask
        && !quote.last_price.is_zero()
}

/// Merge quotes from multiple sources (primary preference)
pub fn merge_quotes(primary: Option<Quote>, fallback: Option<Quote>) -> Option<Quote> {
    match (primary, fallback) {
        (Some(p), _) if validate_quote(&p) => Some(p),
        (_, Some(f)) if validate_quote(&f) => Some(f),
        (Some(p), _) => Some(p),
        (_, Some(f)) => Some(f),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_symbol() {
        assert_eq!(normalize_symbol("BTC-USD"), "BTCUSD");
        assert_eq!(normalize_symbol("eth/usdt"), "ETHUSDT");
        assert_eq!(normalize_symbol("AAPL"), "AAPL");
    }
}
