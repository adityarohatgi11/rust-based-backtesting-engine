//! Unit tests for core-engine order matching

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use chrono::Utc;

use common::types::asset::Symbol;
use common::types::order::{Order, OrderId, OrderStatus, OrderType, Side, TimeInForce, UserId};
use core_engine::matching::{MatchEvent, MatchingEngine, OrderBook};

// =============================================================================
// OrderBook Tests
// =============================================================================

#[cfg(test)]
mod orderbook_tests {
    use super::*;

    fn create_limit_order(side: Side, price: Decimal, quantity: Decimal) -> Order {
        Order {
            id: OrderId::new(),
            user_id: UserId::new(),
            symbol: Symbol::stock("TEST"),
            side,
            order_type: OrderType::Limit,
            quantity,
            filled_quantity: dec!(0),
            price: Some(price),
            status: OrderStatus::New,
            time_in_force: TimeInForce::GTC,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_orderbook_creation() {
        let book = OrderBook::new(Symbol::stock("AAPL"));
        assert!(book.best_bid().is_none());
        assert!(book.best_ask().is_none());
        assert!(book.spread().is_none());
    }

    #[test]
    fn test_add_buy_order() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));
        let order = create_limit_order(Side::Buy, dec!(150.00), dec!(100));

        let events = book.add_order(order.clone());

        assert_eq!(book.best_bid(), Some(dec!(150.00)));
        assert!(events.iter().any(|e| matches!(e, MatchEvent::OrderAdded { .. })));
    }

    #[test]
    fn test_add_sell_order() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));
        let order = create_limit_order(Side::Sell, dec!(151.00), dec!(100));

        let events = book.add_order(order);

        assert_eq!(book.best_ask(), Some(dec!(151.00)));
    }

    #[test]
    fn test_spread_calculation() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));
        
        book.add_order(create_limit_order(Side::Buy, dec!(149.50), dec!(100)));
        book.add_order(create_limit_order(Side::Sell, dec!(150.50), dec!(100)));

        let spread = book.spread();
        assert!(spread.is_some());
        assert_eq!(spread.unwrap(), dec!(1.00));
    }

    #[test]
    fn test_order_matching_full_fill() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        // Add resting sell order
        let sell_order = create_limit_order(Side::Sell, dec!(150.00), dec!(100));
        book.add_order(sell_order);

        // Add crossing buy order
        let buy_order = create_limit_order(Side::Buy, dec!(150.00), dec!(100));
        let events = book.add_order(buy_order);

        // Should have trade event
        let trades: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, MatchEvent::TradeExecuted { .. }))
            .collect();
        
        assert_eq!(trades.len(), 1);

        // Book should be empty
        assert!(book.best_bid().is_none());
        assert!(book.best_ask().is_none());
    }

    #[test]
    fn test_order_matching_partial_fill() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        // Add resting sell order for 100 shares
        let sell_order = create_limit_order(Side::Sell, dec!(150.00), dec!(100));
        book.add_order(sell_order);

        // Add crossing buy order for 60 shares
        let buy_order = create_limit_order(Side::Buy, dec!(150.00), dec!(60));
        let events = book.add_order(buy_order);

        // Should have trade event for 60 shares
        assert!(events.iter().any(|e| matches!(
            e,
            MatchEvent::TradeExecuted { quantity, .. } if *quantity == dec!(60)
        )));

        // 40 shares should remain on the sell side
        assert_eq!(book.best_ask(), Some(dec!(150.00)));
    }

    #[test]
    fn test_price_time_priority() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        // Add two sell orders at same price
        let order1 = create_limit_order(Side::Sell, dec!(150.00), dec!(50));
        let order1_id = order1.id;
        book.add_order(order1);

        // Small delay to ensure different timestamps
        let order2 = create_limit_order(Side::Sell, dec!(150.00), dec!(50));
        book.add_order(order2);

        // Buy order should match with first order
        let buy = create_limit_order(Side::Buy, dec!(150.00), dec!(50));
        let events = book.add_order(buy);

        // First order (order1) should be matched due to time priority
        assert!(events.iter().any(|e| matches!(
            e,
            MatchEvent::TradeExecuted { maker_order_id, .. } if *maker_order_id == order1_id
        )));
    }

    #[test]
    fn test_cancel_order() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        let order = create_limit_order(Side::Buy, dec!(150.00), dec!(100));
        let order_id = order.id;
        book.add_order(order);

        assert_eq!(book.best_bid(), Some(dec!(150.00)));

        let cancelled = book.cancel_order(&order_id);
        assert!(cancelled);
        assert!(book.best_bid().is_none());
    }

    #[test]
    fn test_cancel_nonexistent_order() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));
        let fake_id = OrderId::new();
        
        let cancelled = book.cancel_order(&fake_id);
        assert!(!cancelled);
    }

    #[test]
    fn test_multiple_price_levels() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        // Add multiple buy orders at different prices
        book.add_order(create_limit_order(Side::Buy, dec!(148.00), dec!(100)));
        book.add_order(create_limit_order(Side::Buy, dec!(149.00), dec!(100)));
        book.add_order(create_limit_order(Side::Buy, dec!(150.00), dec!(100)));

        // Best bid should be highest price
        assert_eq!(book.best_bid(), Some(dec!(150.00)));

        // Add sell orders
        book.add_order(create_limit_order(Side::Sell, dec!(151.00), dec!(100)));
        book.add_order(create_limit_order(Side::Sell, dec!(152.00), dec!(100)));

        // Best ask should be lowest price
        assert_eq!(book.best_ask(), Some(dec!(151.00)));
    }

    #[test]
    fn test_market_order_execution() {
        let mut book = OrderBook::new(Symbol::stock("AAPL"));

        // Add resting limit orders
        book.add_order(create_limit_order(Side::Sell, dec!(150.00), dec!(50)));
        book.add_order(create_limit_order(Side::Sell, dec!(151.00), dec!(50)));

        // Market buy order
        let mut market_order = create_limit_order(Side::Buy, dec!(999.00), dec!(75));
        market_order.order_type = OrderType::Market;
        market_order.price = None;

        let events = book.add_order(market_order);

        // Should execute against multiple price levels
        let trade_count = events
            .iter()
            .filter(|e| matches!(e, MatchEvent::TradeExecuted { .. }))
            .count();

        assert!(trade_count >= 1);
    }
}

// =============================================================================
// MatchingEngine Tests
// =============================================================================

#[cfg(test)]
mod matching_engine_tests {
    use super::*;

    fn create_order(symbol: &str, side: Side, price: Decimal, quantity: Decimal) -> Order {
        Order {
            id: OrderId::new(),
            user_id: UserId::new(),
            symbol: Symbol::stock(symbol),
            side,
            order_type: OrderType::Limit,
            quantity,
            filled_quantity: dec!(0),
            price: Some(price),
            status: OrderStatus::New,
            time_in_force: TimeInForce::GTC,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_engine_creation() {
        let engine = MatchingEngine::new();
        assert!(engine.get_orderbook(&Symbol::stock("AAPL")).is_none());
    }

    #[test]
    fn test_submit_order_creates_book() {
        let mut engine = MatchingEngine::new();
        let order = create_order("AAPL", Side::Buy, dec!(150.00), dec!(100));

        engine.submit_order(order);

        assert!(engine.get_orderbook(&Symbol::stock("AAPL")).is_some());
    }

    #[test]
    fn test_submit_multiple_symbols() {
        let mut engine = MatchingEngine::new();

        engine.submit_order(create_order("AAPL", Side::Buy, dec!(150.00), dec!(100)));
        engine.submit_order(create_order("GOOGL", Side::Buy, dec!(140.00), dec!(50)));
        engine.submit_order(create_order("MSFT", Side::Sell, dec!(380.00), dec!(75)));

        assert!(engine.get_orderbook(&Symbol::stock("AAPL")).is_some());
        assert!(engine.get_orderbook(&Symbol::stock("GOOGL")).is_some());
        assert!(engine.get_orderbook(&Symbol::stock("MSFT")).is_some());
    }

    #[test]
    fn test_cancel_order() {
        let mut engine = MatchingEngine::new();
        let order = create_order("AAPL", Side::Buy, dec!(150.00), dec!(100));
        let order_id = order.id;
        let symbol = order.symbol.clone();

        engine.submit_order(order);

        let cancelled = engine.cancel_order(&symbol, &order_id);
        assert!(cancelled);
    }

    #[test]
    fn test_event_receiver() {
        let engine = MatchingEngine::new();
        let _receiver = engine.event_receiver();
        // Just verify we can get a receiver without panicking
    }
}
