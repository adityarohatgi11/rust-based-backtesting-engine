//! Redis client wrapper

use redis::{aio::ConnectionManager, Client, RedisError};
use std::time::Duration;

/// Redis client configuration
#[derive(Debug, Clone)]
pub struct RedisConfig {
    pub url: String,
    pub default_ttl_secs: u64,
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            default_ttl_secs: 300, // 5 minutes
        }
    }
}

impl RedisConfig {
    pub fn from_env() -> Self {
        Self {
            url: std::env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            default_ttl_secs: std::env::var("REDIS_DEFAULT_TTL")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(300),
        }
    }
}

/// Redis cache client with connection manager
#[derive(Clone)]
pub struct RedisCache {
    conn: ConnectionManager,
    default_ttl: Duration,
}

impl RedisCache {
    /// Create a new Redis cache client
    pub async fn new(config: &RedisConfig) -> Result<Self, RedisError> {
        tracing::info!("Connecting to Redis...");

        let client = Client::open(config.url.as_str())?;
        let conn = ConnectionManager::new(client).await?;

        tracing::info!("Redis connection established");

        Ok(Self {
            conn,
            default_ttl: Duration::from_secs(config.default_ttl_secs),
        })
    }

    /// Get a value from cache
    pub async fn get(&mut self, key: &str) -> Result<Option<String>, RedisError> {
        redis::cmd("GET").arg(key).query_async(&mut self.conn).await
    }

    /// Set a value in cache with default TTL
    pub async fn set(&mut self, key: &str, value: &str) -> Result<(), RedisError> {
        self.set_with_ttl(key, value, self.default_ttl).await
    }

    /// Set a value with custom TTL
    pub async fn set_with_ttl(
        &mut self,
        key: &str,
        value: &str,
        ttl: Duration,
    ) -> Result<(), RedisError> {
        redis::cmd("SET")
            .arg(key)
            .arg(value)
            .arg("EX")
            .arg(ttl.as_secs())
            .query_async(&mut self.conn)
            .await
    }

    /// Delete a key
    pub async fn delete(&mut self, key: &str) -> Result<bool, RedisError> {
        let result: i32 = redis::cmd("DEL")
            .arg(key)
            .query_async(&mut self.conn)
            .await?;
        Ok(result > 0)
    }

    /// Check if a key exists
    pub async fn exists(&mut self, key: &str) -> Result<bool, RedisError> {
        let result: i32 = redis::cmd("EXISTS")
            .arg(key)
            .query_async(&mut self.conn)
            .await?;
        Ok(result > 0)
    }

    /// Publish a message to a channel
    pub async fn publish(&mut self, channel: &str, message: &str) -> Result<(), RedisError> {
        redis::cmd("PUBLISH")
            .arg(channel)
            .arg(message)
            .query_async(&mut self.conn)
            .await
    }
}
