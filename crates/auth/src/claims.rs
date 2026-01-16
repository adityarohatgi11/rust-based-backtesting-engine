//! JWT claims structure

use serde::{Deserialize, Serialize};

/// User roles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    User,
    Admin,
    System,
}

impl Default for UserRole {
    fn default() -> Self {
        UserRole::User
    }
}

/// JWT claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (user ID)
    pub sub: String,

    /// User email
    pub email: String,

    /// User role
    pub role: UserRole,

    /// Issuer
    pub iss: String,

    /// Issued at (Unix timestamp)
    pub iat: usize,

    /// Expiration (Unix timestamp)
    pub exp: usize,

    /// Token type (access or refresh)
    pub token_type: String,
}

impl Claims {
    /// Check if this is an access token
    pub fn is_access_token(&self) -> bool {
        self.token_type == "access"
    }

    /// Check if this is a refresh token
    pub fn is_refresh_token(&self) -> bool {
        self.token_type == "refresh"
    }

    /// Check if user is admin
    pub fn is_admin(&self) -> bool {
        matches!(self.role, UserRole::Admin | UserRole::System)
    }
}
