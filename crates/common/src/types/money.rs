//! Money type with decimal precision
//!
//! Provides a Money type that wraps Decimal with currency awareness.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

use super::asset::Currency;

/// Money type with currency and decimal precision
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// The amount in the smallest unit
    pub amount: Decimal,
    /// The currency
    pub currency: Currency,
}

impl Money {
    /// Create a new Money instance
    pub fn new(amount: Decimal, currency: Currency) -> Self {
        Self { amount, currency }
    }

    /// Create USD money
    pub fn usd(amount: Decimal) -> Self {
        Self::new(amount, Currency::Usd)
    }

    /// Create zero money in a given currency
    pub fn zero(currency: Currency) -> Self {
        Self::new(Decimal::ZERO, currency)
    }

    /// Check if the amount is zero
    pub fn is_zero(&self) -> bool {
        self.amount.is_zero()
    }

    /// Check if the amount is positive
    pub fn is_positive(&self) -> bool {
        self.amount.is_sign_positive() && !self.amount.is_zero()
    }

    /// Check if the amount is negative
    pub fn is_negative(&self) -> bool {
        self.amount.is_sign_negative()
    }

    /// Get the absolute value
    pub fn abs(&self) -> Self {
        Self::new(self.amount.abs(), self.currency)
    }

    /// Round to the specified number of decimal places
    pub fn round(&self, dp: u32) -> Self {
        Self::new(self.amount.round_dp(dp), self.currency)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self.currency {
            Currency::Usd => "$",
            Currency::Eur => "€",
            Currency::Gbp => "£",
            Currency::Jpy => "¥",
            Currency::Cny => "¥",
            Currency::Btc => "₿",
            Currency::Eth => "Ξ",
            Currency::Usdt => "$",
        };
        write!(f, "{}{:.2}", symbol, self.amount)
    }
}

impl Add for Money {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        assert_eq!(
            self.currency, other.currency,
            "Cannot add different currencies"
        );
        Self::new(self.amount + other.amount, self.currency)
    }
}

impl Sub for Money {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        assert_eq!(
            self.currency, other.currency,
            "Cannot subtract different currencies"
        );
        Self::new(self.amount - other.amount, self.currency)
    }
}

impl Mul<Decimal> for Money {
    type Output = Self;

    fn mul(self, multiplier: Decimal) -> Self {
        Self::new(self.amount * multiplier, self.currency)
    }
}

impl Div<Decimal> for Money {
    type Output = Self;

    fn div(self, divisor: Decimal) -> Self {
        Self::new(self.amount / divisor, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_money_creation() {
        let money = Money::usd(dec!(100.50));
        assert_eq!(money.amount, dec!(100.50));
        assert_eq!(money.currency, Currency::Usd);
    }

    #[test]
    fn test_money_display() {
        let money = Money::usd(dec!(1234.56));
        assert_eq!(format!("{}", money), "$1234.56");
    }

    #[test]
    fn test_money_addition() {
        let a = Money::usd(dec!(100));
        let b = Money::usd(dec!(50.50));
        let result = a + b;
        assert_eq!(result.amount, dec!(150.50));
    }

    #[test]
    fn test_money_multiplication() {
        let money = Money::usd(dec!(100));
        let result = money * dec!(1.5);
        assert_eq!(result.amount, dec!(150));
    }

    #[test]
    #[should_panic(expected = "Cannot add different currencies")]
    fn test_money_different_currencies_panic() {
        let usd = Money::usd(dec!(100));
        let eur = Money::new(dec!(50), Currency::Eur);
        let _ = usd + eur;
    }
}
