//! Input validation utilities

use rust_decimal::Decimal;

/// Validate that a quantity is positive
pub fn validate_quantity(quantity: Decimal) -> Result<(), &'static str> {
    if quantity <= Decimal::ZERO {
        Err("Quantity must be positive")
    } else {
        Ok(())
    }
}

/// Validate that a price is positive
pub fn validate_price(price: Decimal) -> Result<(), &'static str> {
    if price <= Decimal::ZERO {
        Err("Price must be positive")
    } else {
        Ok(())
    }
}

/// Validate a ticker symbol format
pub fn validate_ticker(ticker: &str) -> Result<(), &'static str> {
    if ticker.is_empty() {
        return Err("Ticker cannot be empty");
    }

    if ticker.len() > 10 {
        return Err("Ticker too long (max 10 characters)");
    }

    // Check for valid characters (alphanumeric, dots, hyphens)
    for c in ticker.chars() {
        if !c.is_alphanumeric() && c != '.' && c != '-' {
            return Err("Ticker contains invalid characters");
        }
    }

    Ok(())
}

/// Validate email format (basic check)
pub fn validate_email(email: &str) -> Result<(), &'static str> {
    if !email.contains('@') || !email.contains('.') {
        return Err("Invalid email format");
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err("Invalid email format");
    }

    Ok(())
}

/// Validate password strength
pub fn validate_password(password: &str) -> Result<(), &'static str> {
    if password.len() < 8 {
        return Err("Password must be at least 8 characters");
    }

    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_numeric());

    if !has_uppercase || !has_lowercase || !has_digit {
        return Err("Password must contain uppercase, lowercase, and numbers");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_validate_quantity() {
        assert!(validate_quantity(dec!(100)).is_ok());
        assert!(validate_quantity(dec!(0.001)).is_ok());
        assert!(validate_quantity(dec!(0)).is_err());
        assert!(validate_quantity(dec!(-10)).is_err());
    }

    #[test]
    fn test_validate_ticker() {
        assert!(validate_ticker("AAPL").is_ok());
        assert!(validate_ticker("BRK.B").is_ok());
        assert!(validate_ticker("BTC-USD").is_ok());
        assert!(validate_ticker("").is_err());
        assert!(validate_ticker("TOOLONGTICKER").is_err());
        assert!(validate_ticker("INVALID!").is_err());
    }

    #[test]
    fn test_validate_email() {
        assert!(validate_email("test@example.com").is_ok());
        assert!(validate_email("invalid").is_err());
        assert!(validate_email("@missing.com").is_err());
    }

    #[test]
    fn test_validate_password() {
        assert!(validate_password("SecurePass123").is_ok());
        assert!(validate_password("short").is_err());
        assert!(validate_password("nouppercase123").is_err());
        assert!(validate_password("NOLOWERCASE123").is_err());
        assert!(validate_password("NoDigitsHere").is_err());
    }
}
