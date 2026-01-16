//! Redis-based rate limiting middleware

use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use redis::AsyncCommands;
use serde::Serialize;
use std::sync::Arc;

use crate::state::AppState;

/// Rate limit configuration
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    /// Maximum requests per window
    pub max_requests: u32,
    /// Window duration in seconds
    pub window_seconds: u64,
    /// Key prefix for Redis
    pub key_prefix: String,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_requests: 100,
            window_seconds: 60,
            key_prefix: "ratelimit".to_string(),
        }
    }
}

impl RateLimitConfig {
    /// Create a strict rate limit (e.g., for auth endpoints)
    pub fn strict() -> Self {
        Self {
            max_requests: 5,
            window_seconds: 60,
            key_prefix: "ratelimit:auth".to_string(),
        }
    }

    /// Create a relaxed rate limit (e.g., for public data)
    pub fn relaxed() -> Self {
        Self {
            max_requests: 300,
            window_seconds: 60,
            key_prefix: "ratelimit:public".to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RateLimitError {
    pub error: String,
    pub retry_after: u64,
}

/// Rate limit check result
#[derive(Debug)]
pub struct RateLimitResult {
    pub allowed: bool,
    pub remaining: u32,
    pub reset_at: u64,
}

/// Check rate limit using Redis
pub async fn check_rate_limit(
    redis: &redis::Client,
    identifier: &str,
    config: &RateLimitConfig,
) -> Result<RateLimitResult, redis::RedisError> {
    let mut conn = redis.get_multiplexed_async_connection().await?;

    let key = format!("{}:{}", config.key_prefix, identifier);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let window_start = now - (now % config.window_seconds);
    let window_key = format!("{}:{}", key, window_start);

    // Increment counter
    let count: u32 = conn.incr(&window_key, 1).await?;

    // Set expiration on first request
    if count == 1 {
        let _: () = conn.expire(&window_key, config.window_seconds as i64).await?;
    }

    let remaining = if count > config.max_requests {
        0
    } else {
        config.max_requests - count
    };

    Ok(RateLimitResult {
        allowed: count <= config.max_requests,
        remaining,
        reset_at: window_start + config.window_seconds,
    })
}

/// Rate limiting middleware
pub async fn rate_limit_middleware(
    State(state): State<Arc<AppState>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    // Get identifier (IP address or user ID)
    let identifier = extract_identifier(&request);
    
    // Determine rate limit config based on path
    let path = request.uri().path();
    let config = if path.contains("/auth/") {
        RateLimitConfig::strict()
    } else if path.contains("/market/") {
        RateLimitConfig::relaxed()
    } else {
        RateLimitConfig::default()
    };

    // Check rate limit
    match check_rate_limit(&state.redis, &identifier, &config).await {
        Ok(result) => {
            if !result.allowed {
                let retry_after = result.reset_at
                    - std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs();

                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    [
                        ("X-RateLimit-Remaining", "0"),
                        ("Retry-After", &retry_after.to_string()),
                    ],
                    Json(RateLimitError {
                        error: "Rate limit exceeded".to_string(),
                        retry_after,
                    }),
                )
                    .into_response();
            }

            // Add rate limit headers to response
            let mut response = next.run(request).await;
            let headers = response.headers_mut();
            headers.insert(
                "X-RateLimit-Remaining",
                result.remaining.to_string().parse().unwrap(),
            );
            headers.insert(
                "X-RateLimit-Reset",
                result.reset_at.to_string().parse().unwrap(),
            );

            response
        }
        Err(e) => {
            tracing::error!("Rate limit check failed: {}", e);
            // Allow request if Redis fails (fail-open)
            next.run(request).await
        }
    }
}

/// Extract identifier from request (IP or user ID)
fn extract_identifier(request: &Request<Body>) -> String {
    // Try to get user ID from auth header
    if let Some(auth_header) = request.headers().get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                // Use a hash of the token as identifier
                return format!("user:{}", &auth_str[7..15]);
            }
        }
    }

    // Fall back to IP address
    request
        .headers()
        .get("X-Forwarded-For")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or("").trim().to_string())
        .or_else(|| {
            request
                .headers()
                .get("X-Real-IP")
                .and_then(|h| h.to_str().ok())
                .map(String::from)
        })
        .unwrap_or_else(|| "unknown".to_string())
}

/// Sliding window rate limiter using Redis sorted sets
pub async fn sliding_window_rate_limit(
    redis: &redis::Client,
    identifier: &str,
    config: &RateLimitConfig,
) -> Result<RateLimitResult, redis::RedisError> {
    let mut conn = redis.get_multiplexed_async_connection().await?;
    
    let key = format!("{}:sliding:{}", config.key_prefix, identifier);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as f64;
    let window_start = now - (config.window_seconds as f64 * 1000.0);

    // Remove old entries
    let _: () = conn.zrembyscore(&key, "-inf", window_start).await?;

    // Count current entries
    let count: u32 = conn.zcard(&key).await?;

    if count >= config.max_requests {
        return Ok(RateLimitResult {
            allowed: false,
            remaining: 0,
            reset_at: (now / 1000.0) as u64 + config.window_seconds,
        });
    }

    // Add new entry
    let _: () = conn.zadd(&key, now, now.to_string()).await?;
    let _: () = conn.expire(&key, config.window_seconds as i64).await?;

    Ok(RateLimitResult {
        allowed: true,
        remaining: config.max_requests - count - 1,
        reset_at: (now / 1000.0) as u64 + config.window_seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = RateLimitConfig::default();
        assert_eq!(config.max_requests, 100);
        assert_eq!(config.window_seconds, 60);
    }

    #[test]
    fn test_config_strict() {
        let config = RateLimitConfig::strict();
        assert_eq!(config.max_requests, 5);
    }

    #[test]
    fn test_config_relaxed() {
        let config = RateLimitConfig::relaxed();
        assert_eq!(config.max_requests, 300);
    }
}
