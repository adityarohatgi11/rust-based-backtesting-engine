//! Social trading features - follow traders and copy trades

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

/// Trader profile for social features
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TraderProfile {
    pub user_id: Uuid,
    pub username: String,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
    pub is_public: bool,
    pub followers_count: i32,
    pub following_count: i32,
    pub total_trades: i32,
    pub win_rate: Decimal,
    pub total_return_pct: Decimal,
    pub created_at: DateTime<Utc>,
}

/// Follow relationship
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Follow {
    pub follower_id: Uuid,
    pub followed_id: Uuid,
    pub copy_trades: bool,
    pub copy_percentage: Decimal,
    pub created_at: DateTime<Utc>,
}

/// Leaderboard entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: i32,
    pub user_id: Uuid,
    pub username: String,
    pub avatar_url: Option<String>,
    pub return_pct: Decimal,
    pub win_rate: Decimal,
    pub followers_count: i32,
    pub total_trades: i32,
}

/// Social trading service
pub struct SocialTradingService {
    pool: PgPool,
}

impl SocialTradingService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get trader profile
    pub async fn get_profile(&self, user_id: Uuid) -> Result<Option<TraderProfile>, sqlx::Error> {
        sqlx::query_as::<_, TraderProfile>(
            r#"
            SELECT 
                u.id as user_id,
                COALESCE(tp.username, u.email) as username,
                tp.bio,
                tp.avatar_url,
                COALESCE(tp.is_public, false) as is_public,
                COALESCE(
                    (SELECT COUNT(*) FROM follows WHERE followed_id = u.id),
                    0
                )::int as followers_count,
                COALESCE(
                    (SELECT COUNT(*) FROM follows WHERE follower_id = u.id),
                    0
                )::int as following_count,
                COALESCE(
                    (SELECT COUNT(*) FROM trades WHERE user_id = u.id),
                    0
                )::int as total_trades,
                COALESCE(tp.win_rate, 0) as win_rate,
                COALESCE(tp.total_return_pct, 0) as total_return_pct,
                u.created_at
            FROM users u
            LEFT JOIN trader_profiles tp ON tp.user_id = u.id
            WHERE u.id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Follow a trader
    pub async fn follow(
        &self,
        follower_id: Uuid,
        followed_id: Uuid,
        copy_trades: bool,
        copy_percentage: Decimal,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO follows (follower_id, followed_id, copy_trades, copy_percentage)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (follower_id, followed_id) 
            DO UPDATE SET copy_trades = $3, copy_percentage = $4
            "#,
        )
        .bind(follower_id)
        .bind(followed_id)
        .bind(copy_trades)
        .bind(copy_percentage)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Unfollow a trader
    pub async fn unfollow(&self, follower_id: Uuid, followed_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM follows WHERE follower_id = $1 AND followed_id = $2")
            .bind(follower_id)
            .bind(followed_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Get followers
    pub async fn get_followers(&self, user_id: Uuid) -> Result<Vec<TraderProfile>, sqlx::Error> {
        sqlx::query_as::<_, TraderProfile>(
            r#"
            SELECT 
                u.id as user_id,
                COALESCE(tp.username, u.email) as username,
                tp.bio,
                tp.avatar_url,
                COALESCE(tp.is_public, false) as is_public,
                0 as followers_count,
                0 as following_count,
                0 as total_trades,
                COALESCE(tp.win_rate, 0) as win_rate,
                COALESCE(tp.total_return_pct, 0) as total_return_pct,
                u.created_at
            FROM follows f
            JOIN users u ON u.id = f.follower_id
            LEFT JOIN trader_profiles tp ON tp.user_id = u.id
            WHERE f.followed_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Get following
    pub async fn get_following(&self, user_id: Uuid) -> Result<Vec<TraderProfile>, sqlx::Error> {
        sqlx::query_as::<_, TraderProfile>(
            r#"
            SELECT 
                u.id as user_id,
                COALESCE(tp.username, u.email) as username,
                tp.bio,
                tp.avatar_url,
                COALESCE(tp.is_public, false) as is_public,
                0 as followers_count,
                0 as following_count,
                0 as total_trades,
                COALESCE(tp.win_rate, 0) as win_rate,
                COALESCE(tp.total_return_pct, 0) as total_return_pct,
                u.created_at
            FROM follows f
            JOIN users u ON u.id = f.followed_id
            LEFT JOIN trader_profiles tp ON tp.user_id = u.id
            WHERE f.follower_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Get leaderboard
    pub async fn get_leaderboard(
        &self,
        period: &str,
        limit: i32,
    ) -> Result<Vec<LeaderboardEntry>, sqlx::Error> {
        let _period_clause = match period {
            "day" => "AND t.executed_at > NOW() - INTERVAL '1 day'",
            "week" => "AND t.executed_at > NOW() - INTERVAL '1 week'",
            "month" => "AND t.executed_at > NOW() - INTERVAL '1 month'",
            _ => "", // all time
        };

        // Simplified leaderboard query
        sqlx::query_as::<_, LeaderboardEntry>(
            r#"
            SELECT 
                ROW_NUMBER() OVER (ORDER BY COALESCE(tp.total_return_pct, 0) DESC)::int as rank,
                u.id as user_id,
                COALESCE(tp.username, u.email) as username,
                tp.avatar_url,
                COALESCE(tp.total_return_pct, 0) as return_pct,
                COALESCE(tp.win_rate, 0) as win_rate,
                COALESCE(
                    (SELECT COUNT(*) FROM follows WHERE followed_id = u.id),
                    0
                )::int as followers_count,
                COALESCE(
                    (SELECT COUNT(*) FROM trades WHERE user_id = u.id),
                    0
                )::int as total_trades
            FROM users u
            LEFT JOIN trader_profiles tp ON tp.user_id = u.id
            WHERE tp.is_public = true
            ORDER BY tp.total_return_pct DESC NULLS LAST
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }

    /// Copy trade from followed trader
    pub async fn copy_trade(
        &self,
        copier_id: Uuid,
        original_trade_id: Uuid,
        copy_percentage: Decimal,
    ) -> Result<Uuid, sqlx::Error> {
        let copied_trade_id: (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO trades (user_id, order_id, symbol, side, quantity, price, total_value, fee)
            SELECT 
                $1,
                NULL,
                t.symbol,
                t.side,
                t.quantity * $3,
                t.price,
                t.total_value * $3,
                t.fee * $3
            FROM trades t
            WHERE t.id = $2
            RETURNING id
            "#,
        )
        .bind(copier_id)
        .bind(original_trade_id)
        .bind(copy_percentage)
        .fetch_one(&self.pool)
        .await?;

        Ok(copied_trade_id.0)
    }
}

/// Social trading migration
pub const SOCIAL_MIGRATION: &str = r#"
-- Trader profiles table
CREATE TABLE IF NOT EXISTS trader_profiles (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    username VARCHAR(50) UNIQUE NOT NULL,
    bio TEXT,
    avatar_url VARCHAR(500),
    is_public BOOLEAN NOT NULL DEFAULT false,
    win_rate DECIMAL(5, 2) NOT NULL DEFAULT 0,
    total_return_pct DECIMAL(10, 2) NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Follows table
CREATE TABLE IF NOT EXISTS follows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    follower_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    followed_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    copy_trades BOOLEAN NOT NULL DEFAULT false,
    copy_percentage DECIMAL(5, 4) NOT NULL DEFAULT 1.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(follower_id, followed_id),
    CHECK(follower_id != followed_id)
);

CREATE INDEX IF NOT EXISTS idx_follows_follower ON follows(follower_id);
CREATE INDEX IF NOT EXISTS idx_follows_followed ON follows(followed_id);
"#;
