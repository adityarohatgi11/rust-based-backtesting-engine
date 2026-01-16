//! Persistence layer for database operations
//!
//! Provides repositories for data access and database connection management.

pub mod postgres;
pub mod redis;
pub mod repositories;

pub use postgres::pool::DbPool;
pub use repositories::order::OrderRepository;
pub use repositories::position::PositionRepository;
pub use repositories::trade::TradeRepository;
pub use repositories::user::UserRepository;
