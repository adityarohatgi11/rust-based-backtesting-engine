//! Authentication and authorization module
//!
//! Provides JWT-based authentication and password hashing.

pub mod claims;
pub mod jwt;
pub mod password;

pub use claims::{Claims, UserRole};
pub use jwt::{JwtConfig, JwtService};
pub use password::PasswordService;
