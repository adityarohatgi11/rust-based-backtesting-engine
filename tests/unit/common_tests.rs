//! Unit tests for common crate types

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::str::FromStr;

use common::types::asset::{AssetClass, Currency, Exchange, Symbol};
use common::types::market::{CandleInterval, OrderBookLevel, OrderBookSnapshot, Quote};
use common::types::order::{Order, OrderId, OrderStatus, OrderType, Side, TimeInForce, UserId};
use common::types::money::Money;
use common::utils::validation;

// =============================================================================
// Asset Type Tests
// =============================================================================

#[cfg(test)]
mod asset_tests {
    use super::*;

    #[test]
    fn test_symbol_creation() {
        let symbol = Symbol::stock("AAPL");
        assert_eq!(symbol.ticker, "AAPL");
        assert_eq!(symbol.asset_class, AssetClass::Stock);
        assert_eq!(symbol.base_currency, Currency::USD);
    }

    #[test]
    fn test_crypto_symbol() {
        let symbol = Symbol::crypto("BTC");
        assert_eq!(symbol.ticker, "BTC");
        assert_eq!(symbol.asset_class, AssetClass::Cryptocurrency);
    }

    #[test]
    fn test_symbol_display() {
        let symbol = Symbol::stock("GOOGL");
        assert_eq!(format!("{}", symbol), "GOOGL");
    }

    #[test]
    fn test_asset_class_variants() {
        assert_eq!(format!("{}", AssetClass::Stock), "Stock");
        assert_eq!(format!("{}", AssetClass::Cryptocurrency), "Cryptocurrency");
        assert_eq!(format!("{}", AssetClass::Etf), "ETF");
    }

    #[test]
    fn test_exchange_variants() {
        assert_eq!(format!("{}", Exchange::NYSE), "NYSE");
        assert_eq!(format!("{}", Exchange::Binance), "Binance");
    }

    #[test]
    fn test_currency_symbols() {
        assert_eq!(Currency::USD.symbol(), "$");
        assert_eq!(Currency::EUR.symbol(), "€");
        assert_eq!(Currency::BTC.symbol(), "₿");
    }
}

// =============================================================================
// Order Type Tests
// =============================================================================

#[cfg(test)]
mod order_tests {
    use super::*;
    use chrono::Utc;

    fn create_test_order() -> Order {
        Order {
            id: OrderId::new(),
            user_id: UserId::new(),
            symbol: Symbol::stock("AAPL"),
            side: Side::Buy,
            order_type: OrderType::Limit,
            quantity: dec!(100),
            filled_quantity: dec!(0),
            price: Some(dec!(150.00)),
            status: OrderStatus::New,
            time_in_force: TimeInForce::GTC,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_order_creation() {
        let order = create_test_order();
        assert_eq!(order.side, Side::Buy);
        assert_eq!(order.status, OrderStatus::New);
        assert_eq!(order.quantity, dec!(100));
    }

    #[test]
    fn test_order_remaining_quantity() {
        let mut order = create_test_order();
        order.filled_quantity = dec!(30);
        assert_eq!(order.remaining_quantity(), dec!(70));
    }

    #[test]
    fn test_order_is_filled() {
        let mut order = create_test_order();
        assert!(!order.is_filled());

        order.filled_quantity = order.quantity;
        assert!(order.is_filled());
    }

    #[test]
    fn test_order_is_active() {
        let order = create_test_order();
        assert!(order.is_active());

        let mut cancelled = create_test_order();
        cancelled.status = OrderStatus::Cancelled;
        assert!(!cancelled.is_active());
    }

    #[test]
    fn test_side_opposite() {
        assert_eq!(Side::Buy.opposite(), Side::Sell);
        assert_eq!(Side::Sell.opposite(), Side::Buy);
    }

    #[test]
    fn test_order_type_display() {
        assert_eq!(format!("{}", OrderType::Market), "Market");
        assert_eq!(format!("{}", OrderType::Limit), "Limit");
        assert_eq!(format!("{}", OrderType::StopLoss), "StopLoss");
    }

    #[test]
    fn test_order_status_transitions() {
        let statuses = [
            OrderStatus::New,
            OrderStatus::PartiallyFilled,
            OrderStatus::Filled,
            OrderStatus::Cancelled,
            OrderStatus::Rejected,
        ];

        for status in &statuses {
            // Just verify all variants exist and can be compared
            assert_eq!(status, status);
        }
    }

    #[test]
    fn test_order_id_uniqueness() {
        let id1 = OrderId::new();
        let id2 = OrderId::new();
        assert_ne!(id1, id2);
    }
}

// =============================================================================
// Market Data Tests
// =============================================================================

#[cfg(test)]
mod market_tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_quote_spread() {
        let quote = Quote {
            symbol: Symbol::stock("AAPL"),
            bid: dec!(149.95),
            ask: dec!(150.05),
            bid_size: dec!(100),
            ask_size: dec!(100),
            last_price: dec!(150.00),
            last_size: dec!(50),
            volume: dec!(1000000),
            timestamp: Utc::now(),
            source: "test".to_string(),
        };

        assert_eq!(quote.spread(), dec!(0.10));
    }

    #[test]
    fn test_quote_mid_price() {
        let quote = Quote {
            symbol: Symbol::stock("AAPL"),
            bid: dec!(100),
            ask: dec!(102),
            bid_size: dec!(100),
            ask_size: dec!(100),
            last_price: dec!(101),
            last_size: dec!(50),
            volume: dec!(1000000),
            timestamp: Utc::now(),
            source: "test".to_string(),
        };

        assert_eq!(quote.mid_price(), dec!(101));
    }

    #[test]
    fn test_orderbook_spread() {
        let orderbook = OrderBookSnapshot {
            symbol: Symbol::stock("AAPL"),
            bids: vec![OrderBookLevel {
                price: dec!(149.95),
                quantity: dec!(100),
                order_count: Some(5),
            }],
            asks: vec![OrderBookLevel {
                price: dec!(150.05),
                quantity: dec!(100),
                order_count: Some(3),
            }],
            timestamp: Utc::now(),
            sequence: 12345,
        };

        let spread = orderbook.spread();
        assert!(spread.is_some());
        assert_eq!(spread.unwrap(), dec!(0.10));
    }

    #[test]
    fn test_candle_interval_seconds() {
        assert_eq!(CandleInterval::OneMinute.to_seconds(), 60);
        assert_eq!(CandleInterval::OneHour.to_seconds(), 3600);
        assert_eq!(CandleInterval::OneDay.to_seconds(), 86400);
        assert_eq!(CandleInterval::OneWeek.to_seconds(), 604800);
    }
}

// =============================================================================
// Money Type Tests
// =============================================================================

#[cfg(test)]
mod money_tests {
    use super::*;

    #[test]
    fn test_money_creation() {
        let money = Money::new(dec!(100.50), Currency::USD);
        assert_eq!(money.amount(), dec!(100.50));
        assert_eq!(money.currency(), Currency::USD);
    }

    #[test]
    fn test_money_usd_helper() {
        let money = Money::usd(dec!(250.00));
        assert_eq!(money.currency(), Currency::USD);
    }

    #[test]
    fn test_money_addition() {
        let m1 = Money::usd(dec!(100.00));
        let m2 = Money::usd(dec!(50.00));
        let result = m1.add(&m2).unwrap();
        assert_eq!(result.amount(), dec!(150.00));
    }

    #[test]
    fn test_money_subtraction() {
        let m1 = Money::usd(dec!(100.00));
        let m2 = Money::usd(dec!(30.00));
        let result = m1.subtract(&m2).unwrap();
        assert_eq!(result.amount(), dec!(70.00));
    }

    #[test]
    fn test_money_multiplication() {
        let money = Money::usd(dec!(100.00));
        let result = money.multiply(dec!(1.5));
        assert_eq!(result.amount(), dec!(150.00));
    }

    #[test]
    fn test_money_currency_mismatch() {
        let usd = Money::usd(dec!(100.00));
        let eur = Money::new(dec!(100.00), Currency::EUR);
        assert!(usd.add(&eur).is_err());
    }

    #[test]
    fn test_money_display() {
        let money = Money::usd(dec!(1234.56));
        let display = format!("{}", money);
        assert!(display.contains("1234.56"));
    }
}

// =============================================================================
// Validation Tests
// =============================================================================

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn test_valid_quantity() {
        assert!(validation::is_valid_quantity(dec!(100)));
        assert!(validation::is_valid_quantity(dec!(0.001)));
    }

    #[test]
    fn test_invalid_quantity() {
        assert!(!validation::is_valid_quantity(dec!(0)));
        assert!(!validation::is_valid_quantity(dec!(-10)));
    }

    #[test]
    fn test_valid_price() {
        assert!(validation::is_valid_price(dec!(150.00)));
        assert!(validation::is_valid_price(dec!(0.0001)));
    }

    #[test]
    fn test_invalid_price() {
        assert!(!validation::is_valid_price(dec!(0)));
        assert!(!validation::is_valid_price(dec!(-50)));
    }

    #[test]
    fn test_valid_ticker() {
        assert!(validation::is_valid_ticker("AAPL"));
        assert!(validation::is_valid_ticker("BTC"));
        assert!(validation::is_valid_ticker("SPY"));
    }

    #[test]
    fn test_invalid_ticker() {
        assert!(!validation::is_valid_ticker(""));
        assert!(!validation::is_valid_ticker("A")); // Too short
        assert!(!validation::is_valid_ticker("TOOLONGTICKERHERE"));
    }

    #[test]
    fn test_valid_email() {
        assert!(validation::is_valid_email("user@example.com"));
        assert!(validation::is_valid_email("test.user@domain.co.uk"));
    }

    #[test]
    fn test_invalid_email() {
        assert!(!validation::is_valid_email(""));
        assert!(!validation::is_valid_email("notanemail"));
        assert!(!validation::is_valid_email("missing@domain"));
    }

    #[test]
    fn test_valid_password() {
        assert!(validation::is_valid_password("SecurePass123"));
        assert!(validation::is_valid_password("MyP@ssw0rd!"));
    }

    #[test]
    fn test_invalid_password() {
        assert!(!validation::is_valid_password("short")); // Too short
        assert!(!validation::is_valid_password("alllowercase123"));
        assert!(!validation::is_valid_password("ALLUPPERCASE123"));
        assert!(!validation::is_valid_password("NoNumbers"));
    }
}
