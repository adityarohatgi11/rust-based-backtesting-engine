//! Market data caching layer

use std::collections::HashMap;
use std::time::{Duration, Instant};

use common::types::market::Quote;

/// Cache entry with TTL
struct CacheEntry<T> {
    value: T,
    expires_at: Instant,
}

impl<T> CacheEntry<T> {
    fn new(value: T, ttl: Duration) -> Self {
        Self {
            value,
            expires_at: Instant::now() + ttl,
        }
    }

    fn is_expired(&self) -> bool {
        Instant::now() > self.expires_at
    }
}

/// Market data cache
pub struct MarketDataCache {
    quotes: HashMap<String, CacheEntry<Quote>>,
    quote_ttl: Duration,
}

impl MarketDataCache {
    pub fn new() -> Self {
        Self {
            quotes: HashMap::new(),
            quote_ttl: Duration::from_secs(5), // 5 second TTL for quotes
        }
    }

    /// Set quote TTL
    pub fn with_quote_ttl(mut self, ttl: Duration) -> Self {
        self.quote_ttl = ttl;
        self
    }

    /// Get a cached quote
    pub fn get_quote(&self, symbol: &str) -> Option<Quote> {
        self.quotes.get(symbol).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(entry.value.clone())
            }
        })
    }

    /// Cache a quote
    pub fn set_quote(&mut self, symbol: &str, quote: Quote) {
        self.quotes
            .insert(symbol.to_string(), CacheEntry::new(quote, self.quote_ttl));
    }

    /// Remove expired entries
    pub fn cleanup(&mut self) {
        self.quotes.retain(|_, entry| !entry.is_expired());
    }

    /// Clear all cached data
    pub fn clear(&mut self) {
        self.quotes.clear();
    }

    /// Get cache stats
    pub fn stats(&self) -> CacheStats {
        let total = self.quotes.len();
        let expired = self.quotes.values().filter(|e| e.is_expired()).count();
        CacheStats {
            total_entries: total,
            expired_entries: expired,
            active_entries: total - expired,
        }
    }
}

impl Default for MarketDataCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Cache statistics
#[derive(Debug)]
pub struct CacheStats {
    pub total_entries: usize,
    pub expired_entries: usize,
    pub active_entries: usize,
}
