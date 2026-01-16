//! Database migrations

use sqlx::PgPool;

/// Run database migrations
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    tracing::info!("Running database migrations...");

    // In production, use sqlx-cli migrations
    // For now, we ensure tables exist
    sqlx::query(
        r#"
        CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
        
        CREATE TABLE IF NOT EXISTS users (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            email VARCHAR(255) UNIQUE NOT NULL,
            password_hash VARCHAR(255) NOT NULL,
            first_name VARCHAR(100),
            last_name VARCHAR(100),
            is_active BOOLEAN DEFAULT true,
            created_at TIMESTAMPTZ DEFAULT NOW(),
            updated_at TIMESTAMPTZ DEFAULT NOW()
        );

        CREATE TABLE IF NOT EXISTS orders (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id),
            symbol VARCHAR(20) NOT NULL,
            side VARCHAR(4) NOT NULL,
            order_type VARCHAR(20) NOT NULL,
            quantity DECIMAL(20, 8) NOT NULL,
            limit_price DECIMAL(20, 8),
            stop_price DECIMAL(20, 8),
            filled_quantity DECIMAL(20, 8) DEFAULT 0,
            average_fill_price DECIMAL(20, 8),
            status VARCHAR(20) NOT NULL DEFAULT 'PENDING',
            time_in_force VARCHAR(10) NOT NULL DEFAULT 'GTC',
            created_at TIMESTAMPTZ DEFAULT NOW(),
            updated_at TIMESTAMPTZ DEFAULT NOW()
        );

        CREATE TABLE IF NOT EXISTS trades (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            buy_order_id UUID NOT NULL REFERENCES orders(id),
            sell_order_id UUID NOT NULL REFERENCES orders(id),
            symbol VARCHAR(20) NOT NULL,
            price DECIMAL(20, 8) NOT NULL,
            quantity DECIMAL(20, 8) NOT NULL,
            executed_at TIMESTAMPTZ DEFAULT NOW()
        );

        CREATE TABLE IF NOT EXISTS positions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id),
            symbol VARCHAR(20) NOT NULL,
            quantity DECIMAL(20, 8) NOT NULL DEFAULT 0,
            average_cost DECIMAL(20, 8) NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ DEFAULT NOW(),
            updated_at TIMESTAMPTZ DEFAULT NOW(),
            UNIQUE(user_id, symbol)
        );

        CREATE TABLE IF NOT EXISTS account_balances (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id),
            currency VARCHAR(10) NOT NULL DEFAULT 'USD',
            balance DECIMAL(20, 8) NOT NULL DEFAULT 0,
            available_balance DECIMAL(20, 8) NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ DEFAULT NOW(),
            updated_at TIMESTAMPTZ DEFAULT NOW(),
            UNIQUE(user_id, currency)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Create indexes if they don't exist
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_orders_user_id ON orders(user_id);
        CREATE INDEX IF NOT EXISTS idx_orders_symbol ON orders(symbol);
        CREATE INDEX IF NOT EXISTS idx_orders_status ON orders(status);
        CREATE INDEX IF NOT EXISTS idx_trades_symbol ON trades(symbol);
        CREATE INDEX IF NOT EXISTS idx_positions_user_id ON positions(user_id);
        "#,
    )
    .execute(pool)
    .await?;

    tracing::info!("Database migrations completed");
    Ok(())
}
