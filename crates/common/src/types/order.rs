//! Order types and structures
//!
//! Defines all order-related types including order types, sides, and statuses.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use super::asset::Symbol;

/// Unique order identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrderId(pub Uuid);

impl OrderId {
    /// Generate a new random order ID
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Create from an existing UUID
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for OrderId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for OrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// User identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

/// Order side (buy or sell)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Side {
    Buy,
    Sell,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Side::Buy => write!(f, "BUY"),
            Side::Sell => write!(f, "SELL"),
        }
    }
}

/// Order type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderType {
    /// Execute immediately at best available price
    Market,
    /// Execute at specified price or better
    Limit,
    /// Trigger a market order when stop price is reached
    Stop,
    /// Trigger a limit order when stop price is reached
    StopLimit,
}

impl fmt::Display for OrderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderType::Market => write!(f, "MARKET"),
            OrderType::Limit => write!(f, "LIMIT"),
            OrderType::Stop => write!(f, "STOP"),
            OrderType::StopLimit => write!(f, "STOP_LIMIT"),
        }
    }
}

/// Time in force - how long the order remains active
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum TimeInForce {
    /// Good till cancelled - remains active until filled or cancelled
    #[default]
    Gtc,
    /// Immediate or cancel - fill what you can immediately, cancel the rest
    Ioc,
    /// Fill or kill - fill entire order immediately or cancel completely
    Fok,
    /// Day order - expires at end of trading day
    Day,
}

impl fmt::Display for TimeInForce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeInForce::Gtc => write!(f, "GTC"),
            TimeInForce::Ioc => write!(f, "IOC"),
            TimeInForce::Fok => write!(f, "FOK"),
            TimeInForce::Day => write!(f, "DAY"),
        }
    }
}

/// Order status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderStatus {
    /// Order has been received but not yet processed
    Pending,
    /// Order is active in the order book
    Open,
    /// Order has been partially filled
    PartiallyFilled,
    /// Order has been completely filled
    Filled,
    /// Order has been cancelled
    Cancelled,
    /// Order was rejected
    Rejected,
    /// Order has expired
    Expired,
}

impl fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "PENDING"),
            OrderStatus::Open => write!(f, "OPEN"),
            OrderStatus::PartiallyFilled => write!(f, "PARTIALLY_FILLED"),
            OrderStatus::Filled => write!(f, "FILLED"),
            OrderStatus::Cancelled => write!(f, "CANCELLED"),
            OrderStatus::Rejected => write!(f, "REJECTED"),
            OrderStatus::Expired => write!(f, "EXPIRED"),
        }
    }
}

/// A trading order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    /// Unique order identifier
    pub id: OrderId,

    /// User who placed the order
    pub user_id: UserId,

    /// The trading symbol
    pub symbol: Symbol,

    /// Buy or sell
    pub side: Side,

    /// Order type (market, limit, etc.)
    pub order_type: OrderType,

    /// Original quantity
    pub quantity: Decimal,

    /// Remaining quantity to be filled
    pub remaining_quantity: Decimal,

    /// Limit price (required for limit and stop-limit orders)
    pub limit_price: Option<Decimal>,

    /// Stop price (required for stop and stop-limit orders)
    pub stop_price: Option<Decimal>,

    /// Average fill price (populated after fills)
    pub average_fill_price: Option<Decimal>,

    /// Time in force
    pub time_in_force: TimeInForce,

    /// Current order status
    pub status: OrderStatus,

    /// When the order was created
    pub created_at: DateTime<Utc>,

    /// When the order was last updated
    pub updated_at: DateTime<Utc>,
}

impl Order {
    /// Create a new market order
    pub fn market(user_id: UserId, symbol: Symbol, side: Side, quantity: Decimal) -> Self {
        let now = Utc::now();
        Self {
            id: OrderId::new(),
            user_id,
            symbol,
            side,
            order_type: OrderType::Market,
            quantity,
            remaining_quantity: quantity,
            limit_price: None,
            stop_price: None,
            average_fill_price: None,
            time_in_force: TimeInForce::Ioc, // Market orders are IOC by default
            status: OrderStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }

    /// Create a new limit order
    pub fn limit(
        user_id: UserId,
        symbol: Symbol,
        side: Side,
        quantity: Decimal,
        limit_price: Decimal,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: OrderId::new(),
            user_id,
            symbol,
            side,
            order_type: OrderType::Limit,
            quantity,
            remaining_quantity: quantity,
            limit_price: Some(limit_price),
            stop_price: None,
            average_fill_price: None,
            time_in_force: TimeInForce::Gtc,
            status: OrderStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }

    /// Check if the order is still active
    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            OrderStatus::Open | OrderStatus::PartiallyFilled | OrderStatus::Pending
        )
    }

    /// Check if the order is complete (filled, cancelled, etc.)
    pub fn is_complete(&self) -> bool {
        matches!(
            self.status,
            OrderStatus::Filled
                | OrderStatus::Cancelled
                | OrderStatus::Rejected
                | OrderStatus::Expired
        )
    }

    /// Get the filled quantity
    pub fn filled_quantity(&self) -> Decimal {
        self.quantity - self.remaining_quantity
    }
}

/// A trade execution (fill)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    /// Unique trade identifier
    pub id: Uuid,

    /// The buy order that was matched
    pub buy_order_id: OrderId,

    /// The sell order that was matched
    pub sell_order_id: OrderId,

    /// The trading symbol
    pub symbol: Symbol,

    /// Execution price
    pub price: Decimal,

    /// Executed quantity
    pub quantity: Decimal,

    /// When the trade was executed
    pub executed_at: DateTime<Utc>,
}

impl Trade {
    pub fn new(
        buy_order_id: OrderId,
        sell_order_id: OrderId,
        symbol: Symbol,
        price: Decimal,
        quantity: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            buy_order_id,
            sell_order_id,
            symbol,
            price,
            quantity,
            executed_at: Utc::now(),
        }
    }

    /// Calculate the trade value
    pub fn value(&self) -> Decimal {
        self.price * self.quantity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_market_order_creation() {
        let user_id = UserId::new();
        let symbol = Symbol::stock("AAPL");
        let order = Order::market(user_id, symbol, Side::Buy, dec!(100));

        assert_eq!(order.order_type, OrderType::Market);
        assert_eq!(order.quantity, dec!(100));
        assert_eq!(order.remaining_quantity, dec!(100));
        assert!(order.is_active());
    }

    #[test]
    fn test_limit_order_creation() {
        let user_id = UserId::new();
        let symbol = Symbol::stock("AAPL");
        let order = Order::limit(user_id, symbol, Side::Sell, dec!(50), dec!(150.50));

        assert_eq!(order.order_type, OrderType::Limit);
        assert_eq!(order.limit_price, Some(dec!(150.50)));
        assert_eq!(order.time_in_force, TimeInForce::Gtc);
    }

    #[test]
    fn test_filled_quantity() {
        let user_id = UserId::new();
        let symbol = Symbol::stock("AAPL");
        let mut order = Order::market(user_id, symbol, Side::Buy, dec!(100));
        order.remaining_quantity = dec!(30);

        assert_eq!(order.filled_quantity(), dec!(70));
    }
}
