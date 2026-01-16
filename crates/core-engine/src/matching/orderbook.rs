//! Order book implementation with price-time priority

use common::types::asset::Symbol;
use common::types::order::{Order, OrderId, Side};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, VecDeque};

/// Result of matching an order
#[derive(Debug, Clone)]
pub struct MatchResult {
    /// Fills that occurred
    pub fills: Vec<Fill>,
    /// Remaining quantity (if any)
    pub remaining_quantity: Decimal,
    /// Whether the order was added to the book
    pub added_to_book: bool,
}

/// A single fill (partial or complete)
#[derive(Debug, Clone)]
pub struct Fill {
    pub maker_order_id: OrderId,
    pub taker_order_id: OrderId,
    pub price: Decimal,
    pub quantity: Decimal,
}

/// Order book with price-time priority
pub struct OrderBook {
    /// The symbol this book is for
    symbol: Symbol,
    /// Bid orders (buy) - highest price first
    bids: BTreeMap<Decimal, VecDeque<Order>>,
    /// Ask orders (sell) - lowest price first  
    asks: BTreeMap<Decimal, VecDeque<Order>>,
    /// Last trade price
    last_trade_price: Option<Decimal>,
    /// Order lookup by ID
    order_index: std::collections::HashMap<OrderId, (Side, Decimal)>,
}

impl OrderBook {
    /// Create a new order book for a symbol
    pub fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            last_trade_price: None,
            order_index: std::collections::HashMap::new(),
        }
    }

    /// Get the symbol for this order book
    pub fn symbol(&self) -> &Symbol {
        &self.symbol
    }

    /// Get the best bid price
    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.keys().next_back().copied()
    }

    /// Get the best ask price
    pub fn best_ask(&self) -> Option<Decimal> {
        self.asks.keys().next().copied()
    }

    /// Get the current spread
    pub fn spread(&self) -> Option<Decimal> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    /// Get the last trade price
    pub fn last_trade_price(&self) -> Option<Decimal> {
        self.last_trade_price
    }

    /// Add an order to the book and attempt to match
    pub fn add_order(&mut self, order: Order) -> MatchResult {
        match order.side {
            Side::Buy => self.match_buy_order(order),
            Side::Sell => self.match_sell_order(order),
        }
    }

    /// Match a buy order against asks
    fn match_buy_order(&mut self, mut order: Order) -> MatchResult {
        let mut fills = Vec::new();
        let taker_order_id = order.id;

        // While we have remaining quantity and there are asks to match
        while order.remaining_quantity > Decimal::ZERO {
            // Get the best ask price
            let best_ask = match self.asks.keys().next().copied() {
                Some(price) => price,
                None => break,
            };

            // For limit orders, check if the price is acceptable
            if let Some(limit_price) = order.limit_price {
                if best_ask > limit_price {
                    break;
                }
            }

            // Get orders at the best ask price
            let ask_orders = self.asks.get_mut(&best_ask).unwrap();

            while order.remaining_quantity > Decimal::ZERO && !ask_orders.is_empty() {
                let maker_order = ask_orders.front_mut().unwrap();
                let fill_quantity = order.remaining_quantity.min(maker_order.remaining_quantity);

                // Create the fill
                fills.push(Fill {
                    maker_order_id: maker_order.id,
                    taker_order_id,
                    price: best_ask,
                    quantity: fill_quantity,
                });

                // Update quantities
                order.remaining_quantity -= fill_quantity;
                maker_order.remaining_quantity -= fill_quantity;

                // Remove filled maker orders
                if maker_order.remaining_quantity.is_zero() {
                    let filled_order = ask_orders.pop_front().unwrap();
                    self.order_index.remove(&filled_order.id);
                }
            }

            // Remove empty price level
            if ask_orders.is_empty() {
                self.asks.remove(&best_ask);
            }

            // Update last trade price
            if !fills.is_empty() {
                self.last_trade_price = Some(best_ask);
            }
        }

        // Add remaining quantity to the book (for limit orders)
        let added_to_book =
            if order.remaining_quantity > Decimal::ZERO && order.limit_price.is_some() {
                let price = order.limit_price.unwrap();
                self.order_index.insert(order.id, (Side::Buy, price));
                self.bids.entry(price).or_default().push_back(order.clone());
                true
            } else {
                false
            };

        MatchResult {
            fills,
            remaining_quantity: order.remaining_quantity,
            added_to_book,
        }
    }

    /// Match a sell order against bids
    fn match_sell_order(&mut self, mut order: Order) -> MatchResult {
        let mut fills = Vec::new();
        let taker_order_id = order.id;

        // While we have remaining quantity and there are bids to match
        while order.remaining_quantity > Decimal::ZERO {
            // Get the best bid price
            let best_bid = match self.bids.keys().next_back().copied() {
                Some(price) => price,
                None => break,
            };

            // For limit orders, check if the price is acceptable
            if let Some(limit_price) = order.limit_price {
                if best_bid < limit_price {
                    break;
                }
            }

            // Get orders at the best bid price
            let bid_orders = self.bids.get_mut(&best_bid).unwrap();

            while order.remaining_quantity > Decimal::ZERO && !bid_orders.is_empty() {
                let maker_order = bid_orders.front_mut().unwrap();
                let fill_quantity = order.remaining_quantity.min(maker_order.remaining_quantity);

                // Create the fill
                fills.push(Fill {
                    maker_order_id: maker_order.id,
                    taker_order_id,
                    price: best_bid,
                    quantity: fill_quantity,
                });

                // Update quantities
                order.remaining_quantity -= fill_quantity;
                maker_order.remaining_quantity -= fill_quantity;

                // Remove filled maker orders
                if maker_order.remaining_quantity.is_zero() {
                    let filled_order = bid_orders.pop_front().unwrap();
                    self.order_index.remove(&filled_order.id);
                }
            }

            // Remove empty price level
            if bid_orders.is_empty() {
                self.bids.remove(&best_bid);
            }

            // Update last trade price
            if !fills.is_empty() {
                self.last_trade_price = Some(best_bid);
            }
        }

        // Add remaining quantity to the book (for limit orders)
        let added_to_book =
            if order.remaining_quantity > Decimal::ZERO && order.limit_price.is_some() {
                let price = order.limit_price.unwrap();
                self.order_index.insert(order.id, (Side::Sell, price));
                self.asks.entry(price).or_default().push_back(order.clone());
                true
            } else {
                false
            };

        MatchResult {
            fills,
            remaining_quantity: order.remaining_quantity,
            added_to_book,
        }
    }

    /// Cancel an order by ID
    pub fn cancel_order(&mut self, order_id: OrderId) -> Option<Order> {
        let (side, price) = self.order_index.remove(&order_id)?;

        let orders = match side {
            Side::Buy => self.bids.get_mut(&price)?,
            Side::Sell => self.asks.get_mut(&price)?,
        };

        let pos = orders.iter().position(|o| o.id == order_id)?;
        let order = orders.remove(pos)?;

        // Clean up empty price levels
        match side {
            Side::Buy => {
                if self.bids.get(&price).map_or(true, |o| o.is_empty()) {
                    self.bids.remove(&price);
                }
            }
            Side::Sell => {
                if self.asks.get(&price).map_or(true, |o| o.is_empty()) {
                    self.asks.remove(&price);
                }
            }
        }

        Some(order)
    }

    /// Get the number of bid levels
    pub fn bid_levels(&self) -> usize {
        self.bids.len()
    }

    /// Get the number of ask levels
    pub fn ask_levels(&self) -> usize {
        self.asks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::types::order::{Order, UserId};
    use rust_decimal_macros::dec;

    fn create_test_book() -> OrderBook {
        OrderBook::new(Symbol::stock("AAPL"))
    }

    #[test]
    fn test_add_limit_buy_order() {
        let mut book = create_test_book();
        let order = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Buy,
            dec!(100),
            dec!(150),
        );

        let result = book.add_order(order);

        assert!(result.fills.is_empty());
        assert!(result.added_to_book);
        assert_eq!(book.best_bid(), Some(dec!(150)));
    }

    #[test]
    fn test_matching_orders() {
        let mut book = create_test_book();

        // Add a sell order first
        let sell = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Sell,
            dec!(50),
            dec!(150),
        );
        book.add_order(sell);

        // Add a matching buy order
        let buy = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Buy,
            dec!(50),
            dec!(150),
        );
        let result = book.add_order(buy);

        assert_eq!(result.fills.len(), 1);
        assert_eq!(result.fills[0].quantity, dec!(50));
        assert_eq!(result.fills[0].price, dec!(150));
        assert!(!result.added_to_book);
    }

    #[test]
    fn test_partial_fill() {
        let mut book = create_test_book();

        // Add a sell order
        let sell = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Sell,
            dec!(30),
            dec!(150),
        );
        book.add_order(sell);

        // Add a larger buy order
        let buy = Order::limit(
            UserId::new(),
            Symbol::stock("AAPL"),
            Side::Buy,
            dec!(50),
            dec!(150),
        );
        let result = book.add_order(buy);

        assert_eq!(result.fills.len(), 1);
        assert_eq!(result.fills[0].quantity, dec!(30));
        assert_eq!(result.remaining_quantity, dec!(20));
        assert!(result.added_to_book);
    }
}
