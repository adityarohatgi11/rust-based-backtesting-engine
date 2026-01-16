//! Time utilities for market hours and trading calendars

use chrono::{DateTime, Datelike, NaiveTime, Timelike, Utc, Weekday};

/// US market trading hours in Eastern Time
pub struct USMarketHours;

impl USMarketHours {
    /// Regular market open time (9:30 AM ET)
    pub const MARKET_OPEN: NaiveTime = match NaiveTime::from_hms_opt(9, 30, 0) {
        Some(t) => t,
        None => panic!("Invalid time"),
    };

    /// Regular market close time (4:00 PM ET)
    pub const MARKET_CLOSE: NaiveTime = match NaiveTime::from_hms_opt(16, 0, 0) {
        Some(t) => t,
        None => panic!("Invalid time"),
    };

    /// Pre-market open time (4:00 AM ET)
    pub const PRE_MARKET_OPEN: NaiveTime = match NaiveTime::from_hms_opt(4, 0, 0) {
        Some(t) => t,
        None => panic!("Invalid time"),
    };

    /// After-hours close time (8:00 PM ET)
    pub const AFTER_HOURS_CLOSE: NaiveTime = match NaiveTime::from_hms_opt(20, 0, 0) {
        Some(t) => t,
        None => panic!("Invalid time"),
    };
}

/// Check if a given time is during regular US market hours
pub fn is_us_market_open(dt: &DateTime<Utc>) -> bool {
    // Convert to Eastern Time (simplified - doesn't handle DST)
    // In production, use chrono-tz crate
    let eastern_offset = -5; // EST (use -4 for EDT)
    let eastern_hour = (dt.hour() as i32 + eastern_offset).rem_euclid(24) as u32;

    // Check if it's a weekday
    let weekday = dt.weekday();
    if weekday == Weekday::Sat || weekday == Weekday::Sun {
        return false;
    }

    // Check market hours (9:30 - 16:00)
    let market_open_minutes = 9 * 60 + 30;
    let market_close_minutes = 16 * 60;
    let current_minutes = eastern_hour * 60 + dt.minute();

    current_minutes >= market_open_minutes && current_minutes < market_close_minutes
}

/// Check if crypto markets are open (always true - 24/7)
pub fn is_crypto_market_open(_dt: &DateTime<Utc>) -> bool {
    true
}

/// Format duration in a human-readable way
pub fn format_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{}s", seconds)
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else if seconds < 86400 {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    } else {
        format!("{}d {}h", seconds / 86400, (seconds % 86400) / 3600)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(30), "30s");
        assert_eq!(format_duration(90), "1m 30s");
        assert_eq!(format_duration(3661), "1h 1m");
        assert_eq!(format_duration(90061), "1d 1h");
    }

    #[test]
    fn test_crypto_always_open() {
        let now = Utc::now();
        assert!(is_crypto_market_open(&now));
    }
}
