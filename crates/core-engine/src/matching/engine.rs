//! Matching engine that manages multiple order books

use common::types::asset::Symbol;
use common::types::order::{Order, OrderId, Trade};
use common::TradingError;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

use super::orderbook::{Fill, MatchResult, OrderBook};

/// Events emitted by the matching engine
#[derive(Debug, Clone)]
pub enum MatchEvent {
    /// A new trade was executed
    Trade(Trade),
    /// An order was added to the book
    OrderAdded(Order),
    /// An order was cancelled
    OrderCancelled(OrderId),
    /// An order was filled
    OrderFilled(OrderId),
    /// An order was partially filled
    OrderPartiallyFilled {
        order_id: OrderId,
        filled_quantity: rust_decimal::Decimal,
    },
}

/// The main matching engine
pub struct MatchingEngine {
    /// Order books for each symbol
    books: DashMap<String, OrderBook>,
    /// Event sender for trade notifications
    event_tx: mpsc::Sender<MatchEvent>,
}

impl MatchingEngine {
    /// Create a new matching engine
    pub fn new(event_tx: mpsc::Sender<MatchEvent>) -> Self {
        Self {
            books: DashMap::new(),
            event_tx,
        }
    }

    /// Submit an order for matching
    pub async fn submit_order(&self, order: Order) -> Result<MatchResult, TradingError> {
        let symbol_key = order.symbol.ticker.clone();

        // Get or create the order book
        let mut book = self
            .books
            .entry(symbol_key.clone())
            .or_insert_with(|| OrderBook::new(order.symbol.clone()));

        // Attempt to match the order
        let result = book.add_order(order.clone());

        // Emit events for fills
        for fill in &result.fills {
            let trade = Trade::new(
                if order.side == common::types::order::Side::Buy {
                    order.id
                } else {
                    fill.maker_order_id
                },
                if order.side == common::types::order::Side::Sell {
                    order.id
                } else {
                    fill.maker_order_id
                },
                order.symbol.clone(),
                fill.price,
                fill.quantity,
            );

            let _ = self.event_tx.send(MatchEvent::Trade(trade)).await;
        }

        // Emit event if order was added to book
        if result.added_to_book {
            let _ = self.event_tx.send(MatchEvent::OrderAdded(order)).await;
        }

        Ok(result)
    }

    /// Cancel an order
    pub async fn cancel_order(
        &self,
        symbol: &str,
        order_id: OrderId,
    ) -> Result<Order, TradingError> {
        let mut book = self
            .books
            .get_mut(symbol)
            .ok_or_else(|| TradingError::OrderNotFound(order_id.to_string()))?;

        let order = book
            .cancel_order(order_id)
            .ok_or_else(|| TradingError::OrderNotFound(order_id.to_string()))?;

        let _ = self
            .event_tx
            .send(MatchEvent::OrderCancelled(order_id))
            .await;

        Ok(order)
    }

    /// Get the best bid for a symbol
    pub fn best_bid(&self, symbol: &str) -> Option<rust_decimal::Decimal> {
        self.books.get(symbol).and_then(|book| book.best_bid())
    }

    /// Get the best ask for a symbol
    pub fn best_ask(&self, symbol: &str) -> Option<rust_decimal::Decimal> {
        self.books.get(symbol).and_then(|book| book.best_ask())
    }

    /// Get the spread for a symbol
    pub fn spread(&self, symbol: &str) -> Option<rust_decimal::Decimal> {
        self.books.get(symbol).and_then(|book| book.spread())
    }

    /// Get the number of active symbols
    pub fn active_symbols(&self) -> usize {
        self.books.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::types::order::{Side, UserId};
    use rust_decimal_macros::dec;

    #[tokio::test]
    async fn test_submit_order() {
        let (tx, mut rx) = mpsc::channel(100);
        let engine = MatchingEngine::new(tx);

        let order = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Buy,
            dec!(100),
            dec!(150),
        );
        let result = engine.submit_order(order).await.unwrap();

        assert!(result.added_to_book);
        assert!(result.fills.is_empty());

        // Check event was emitted
        let event = rx.try_recv().unwrap();
        assert!(matches!(event, MatchEvent::OrderAdded(_)));
    }

    #[tokio::test]
    async fn test_matching() {
        let (tx, mut rx) = mpsc::channel(100);
        let engine = MatchingEngine::new(tx);

        // Add a sell order
        let sell = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Sell,
            dec!(100),
            dec!(150),
        );
        engine.submit_order(sell).await.unwrap();

        // Add a matching buy order
        let buy = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Buy,
            dec!(100),
            dec!(150),
        );
        let result = engine.submit_order(buy).await.unwrap();

        assert!(!result.fills.is_empty());
        assert_eq!(result.fills[0].quantity, dec!(100));
    }

    use common::types::asset::Symbol;
}
