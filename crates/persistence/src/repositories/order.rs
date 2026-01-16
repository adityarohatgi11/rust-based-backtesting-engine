//! Order repository

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Order entity from database
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OrderEntity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub symbol: String,
    pub side: String,
    pub order_type: String,
    pub quantity: Decimal,
    pub limit_price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub filled_quantity: Decimal,
    pub average_fill_price: Option<Decimal>,
    pub status: String,
    pub time_in_force: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Order creation data
#[derive(Debug)]
pub struct CreateOrder {
    pub user_id: Uuid,
    pub symbol: String,
    pub side: String,
    pub order_type: String,
    pub quantity: Decimal,
    pub limit_price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub time_in_force: String,
}

/// Order repository
#[derive(Clone)]
pub struct OrderRepository {
    pool: PgPool,
}

impl OrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new order
    pub async fn create(&self, data: CreateOrder) -> Result<OrderEntity, sqlx::Error> {
        let order = sqlx::query_as::<_, OrderEntity>(
            r#"
            INSERT INTO orders (user_id, symbol, side, order_type, quantity, limit_price, stop_price, time_in_force)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(data.user_id)
        .bind(&data.symbol)
        .bind(&data.side)
        .bind(&data.order_type)
        .bind(data.quantity)
        .bind(data.limit_price)
        .bind(data.stop_price)
        .bind(&data.time_in_force)
        .fetch_one(&self.pool)
        .await?;

        Ok(order)
    }

    /// Find order by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<OrderEntity>, sqlx::Error> {
        sqlx::query_as::<_, OrderEntity>("SELECT * FROM orders WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Find orders by user ID
    pub async fn find_by_user_id(
        &self,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<OrderEntity>, sqlx::Error> {
        sqlx::query_as::<_, OrderEntity>(
            r#"
            SELECT * FROM orders
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }

    /// Find open orders by user
    pub async fn find_open_by_user_id(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<OrderEntity>, sqlx::Error> {
        sqlx::query_as::<_, OrderEntity>(
            r#"
            SELECT * FROM orders
            WHERE user_id = $1 AND status IN ('PENDING', 'OPEN', 'PARTIALLY_FILLED')
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Update order status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: &str,
        filled_quantity: Option<Decimal>,
        average_fill_price: Option<Decimal>,
    ) -> Result<Option<OrderEntity>, sqlx::Error> {
        sqlx::query_as::<_, OrderEntity>(
            r#"
            UPDATE orders
            SET status = $2,
                filled_quantity = COALESCE($3, filled_quantity),
                average_fill_price = COALESCE($4, average_fill_price),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status)
        .bind(filled_quantity)
        .bind(average_fill_price)
        .fetch_optional(&self.pool)
        .await
    }

    /// Cancel an order
    pub async fn cancel(
        &self,
        id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<OrderEntity>, sqlx::Error> {
        sqlx::query_as::<_, OrderEntity>(
            r#"
            UPDATE orders
            SET status = 'CANCELLED', updated_at = NOW()
            WHERE id = $1 AND user_id = $2 AND status IN ('PENDING', 'OPEN', 'PARTIALLY_FILLED')
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Count orders by user
    pub async fn count_by_user_id(&self, user_id: Uuid) -> Result<i64, sqlx::Error> {
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM orders WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;
        Ok(result.0)
    }
}
