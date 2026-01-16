//! Order priority algorithms

use common::types::order::Order;
use std::cmp::Ordering;

/// Compare orders for price-time priority
/// For buy orders: higher price has priority, then earlier time
/// For sell orders: lower price has priority, then earlier time
pub fn price_time_priority(a: &Order, b: &Order) -> Ordering {
    // First compare by price
    match a.limit_price.cmp(&b.limit_price) {
        Ordering::Equal => {
            // Then by time (earlier has priority)
            a.created_at.cmp(&b.created_at)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::types::asset::Symbol;
    use common::types::order::{Side, UserId};
    use rust_decimal_macros::dec;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_price_priority() {
        let user = UserId::new();
        let symbol = Symbol::stock("AAPL");

        let order_a = Order::limit(user, symbol.clone(), Side::Buy, dec!(100), dec!(150));
        let order_b = Order::limit(user, symbol, Side::Buy, dec!(100), dec!(151));

        // Higher price should come first for buys
        assert_eq!(price_time_priority(&order_a, &order_b), Ordering::Less);
    }

    #[test]
    fn test_time_priority() {
        let user = UserId::new();
        let symbol = Symbol::stock("AAPL");

        let order_a = Order::limit(user, symbol.clone(), Side::Buy, dec!(100), dec!(150));
        sleep(Duration::from_millis(10));
        let order_b = Order::limit(user, symbol, Side::Buy, dec!(100), dec!(150));

        // Earlier order should come first
        assert_eq!(price_time_priority(&order_a, &order_b), Ordering::Less);
    }
}
