//! Position repository

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Position entity from database
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PositionEntity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub symbol: String,
    pub quantity: Decimal,
    pub average_cost: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Position repository
#[derive(Clone)]
pub struct PositionRepository {
    pool: PgPool,
}

impl PositionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get or create a position for a user/symbol
    pub async fn get_or_create(
        &self,
        user_id: Uuid,
        symbol: &str,
    ) -> Result<PositionEntity, sqlx::Error> {
        // First, try to insert
        let insert_result = sqlx::query_as::<_, PositionEntity>(
            r#"
            INSERT INTO positions (user_id, symbol, quantity, average_cost)
            VALUES ($1, $2, 0, 0)
            ON CONFLICT (user_id, symbol) DO NOTHING
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(symbol)
        .fetch_optional(&self.pool)
        .await?;

        // If insert returned a row, use it; otherwise fetch existing
        match insert_result {
            Some(position) => Ok(position),
            None => {
                // Position already exists, fetch it
                self.find_by_user_and_symbol(user_id, symbol)
                    .await?
                    .ok_or_else(|| sqlx::Error::RowNotFound)
            }
        }
    }

    /// Find position by user and symbol
    pub async fn find_by_user_and_symbol(
        &self,
        user_id: Uuid,
        symbol: &str,
    ) -> Result<Option<PositionEntity>, sqlx::Error> {
        sqlx::query_as::<_, PositionEntity>(
            "SELECT * FROM positions WHERE user_id = $1 AND symbol = $2",
        )
        .bind(user_id)
        .bind(symbol)
        .fetch_optional(&self.pool)
        .await
    }

    /// Get all positions for a user
    pub async fn find_by_user_id(&self, user_id: Uuid) -> Result<Vec<PositionEntity>, sqlx::Error> {
        sqlx::query_as::<_, PositionEntity>(
            "SELECT * FROM positions WHERE user_id = $1 AND quantity != 0 ORDER BY symbol",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Update position (add quantity, recalculate average cost)
    pub async fn update_position(
        &self,
        user_id: Uuid,
        symbol: &str,
        quantity_change: Decimal,
        price: Decimal,
    ) -> Result<PositionEntity, sqlx::Error> {
        // This uses a transaction to ensure atomicity
        sqlx::query_as::<_, PositionEntity>(
            r#"
            INSERT INTO positions (user_id, symbol, quantity, average_cost)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (user_id, symbol) DO UPDATE SET
                quantity = positions.quantity + $3,
                average_cost = CASE
                    WHEN $3 > 0 THEN
                        (positions.quantity * positions.average_cost + $3 * $4) / (positions.quantity + $3)
                    ELSE
                        positions.average_cost
                END,
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(symbol)
        .bind(quantity_change)
        .bind(price)
        .fetch_one(&self.pool)
        .await
    }

    /// Close a position (set quantity to 0)
    pub async fn close_position(
        &self,
        user_id: Uuid,
        symbol: &str,
    ) -> Result<Option<PositionEntity>, sqlx::Error> {
        sqlx::query_as::<_, PositionEntity>(
            r#"
            UPDATE positions
            SET quantity = 0, updated_at = NOW()
            WHERE user_id = $1 AND symbol = $2
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(symbol)
        .fetch_optional(&self.pool)
        .await
    }

    /// Get total portfolio value (requires price data)
    pub async fn get_total_quantity(&self, user_id: Uuid) -> Result<Decimal, sqlx::Error> {
        let result: (Decimal,) =
            sqlx::query_as("SELECT COALESCE(SUM(quantity), 0) FROM positions WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&self.pool)
                .await?;
        Ok(result.0)
    }
}
