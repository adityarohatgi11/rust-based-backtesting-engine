//! Real-time feed management

use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

use common::types::market::Quote;

/// Real-time feed manager
pub struct FeedManager {
    subscriptions: Arc<RwLock<HashSet<String>>>,
    quote_tx: broadcast::Sender<Quote>,
}

impl FeedManager {
    pub fn new() -> Self {
        let (quote_tx, _) = broadcast::channel(10000);
        Self {
            subscriptions: Arc::new(RwLock::new(HashSet::new())),
            quote_tx,
        }
    }

    /// Subscribe to a symbol
    pub async fn subscribe(&self, symbol: &str) {
        let mut subs = self.subscriptions.write().await;
        subs.insert(symbol.to_uppercase());
        tracing::info!("Subscribed to {}", symbol);
    }

    /// Unsubscribe from a symbol
    pub async fn unsubscribe(&self, symbol: &str) {
        let mut subs = self.subscriptions.write().await;
        subs.remove(&symbol.to_uppercase());
        tracing::info!("Unsubscribed from {}", symbol);
    }

    /// Check if subscribed to a symbol
    pub async fn is_subscribed(&self, symbol: &str) -> bool {
        let subs = self.subscriptions.read().await;
        subs.contains(&symbol.to_uppercase())
    }

    /// Get all subscriptions
    pub async fn get_subscriptions(&self) -> Vec<String> {
        let subs = self.subscriptions.read().await;
        subs.iter().cloned().collect()
    }

    /// Get quote receiver
    pub fn quote_receiver(&self) -> broadcast::Receiver<Quote> {
        self.quote_tx.subscribe()
    }

    /// Broadcast a quote
    pub fn broadcast_quote(&self, quote: Quote) {
        let _ = self.quote_tx.send(quote);
    }
}

impl Default for FeedManager {
    fn default() -> Self {
        Self::new()
    }
}
