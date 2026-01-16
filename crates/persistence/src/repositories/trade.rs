//! Trade repository

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Trade entity from database
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TradeEntity {
    pub id: Uuid,
    pub buy_order_id: Uuid,
    pub sell_order_id: Uuid,
    pub symbol: String,
    pub price: Decimal,
    pub quantity: Decimal,
    pub executed_at: DateTime<Utc>,
}

/// Trade creation data
#[derive(Debug)]
pub struct CreateTrade {
    pub buy_order_id: Uuid,
    pub sell_order_id: Uuid,
    pub symbol: String,
    pub price: Decimal,
    pub quantity: Decimal,
}

/// Trade repository
#[derive(Clone)]
pub struct TradeRepository {
    pool: PgPool,
}

impl TradeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Record a new trade
    pub async fn create(&self, data: CreateTrade) -> Result<TradeEntity, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>(
            r#"
            INSERT INTO trades (buy_order_id, sell_order_id, symbol, price, quantity)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(data.buy_order_id)
        .bind(data.sell_order_id)
        .bind(&data.symbol)
        .bind(data.price)
        .bind(data.quantity)
        .fetch_one(&self.pool)
        .await
    }

    /// Find trade by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<TradeEntity>, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>("SELECT * FROM trades WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Find trades by order ID (either buy or sell)
    pub async fn find_by_order_id(&self, order_id: Uuid) -> Result<Vec<TradeEntity>, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>(
            "SELECT * FROM trades WHERE buy_order_id = $1 OR sell_order_id = $1 ORDER BY executed_at DESC",
        )
        .bind(order_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Find trades by symbol
    pub async fn find_by_symbol(
        &self,
        symbol: &str,
        limit: i64,
    ) -> Result<Vec<TradeEntity>, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>(
            "SELECT * FROM trades WHERE symbol = $1 ORDER BY executed_at DESC LIMIT $2",
        )
        .bind(symbol)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }

    /// Get recent trades
    pub async fn get_recent(&self, limit: i64) -> Result<Vec<TradeEntity>, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>("SELECT * FROM trades ORDER BY executed_at DESC LIMIT $1")
            .bind(limit)
            .fetch_all(&self.pool)
            .await
    }

    /// Get user's trade history
    pub async fn find_by_user_id(
        &self,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<TradeEntity>, sqlx::Error> {
        sqlx::query_as::<_, TradeEntity>(
            r#"
            SELECT t.* FROM trades t
            JOIN orders o ON (t.buy_order_id = o.id OR t.sell_order_id = o.id)
            WHERE o.user_id = $1
            ORDER BY t.executed_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }
}
