//! Authenticated user extractor

use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::AppState;
use auth::Claims;

/// Authenticated user extracted from JWT
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub claims: Claims,
}

#[derive(Debug, Serialize)]
pub struct AuthError {
    pub error: String,
    pub message: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = (StatusCode, Json<AuthError>);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Extract authorization header
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(AuthError {
                        error: "MISSING_TOKEN".to_string(),
                        message: "Authorization header required".to_string(),
                    }),
                )
            })?;

        // Extract bearer token
        let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(AuthError {
                    error: "INVALID_TOKEN_FORMAT".to_string(),
                    message: "Expected 'Bearer <token>'".to_string(),
                }),
            )
        })?;

        // Verify token
        let claims = state.jwt_service.verify_token(token).map_err(|e| {
            (
                StatusCode::UNAUTHORIZED,
                Json(AuthError {
                    error: "INVALID_TOKEN".to_string(),
                    message: format!("Token verification failed: {:?}", e),
                }),
            )
        })?;

        // Ensure it's an access token
        if !claims.is_access_token() {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(AuthError {
                    error: "INVALID_TOKEN_TYPE".to_string(),
                    message: "Expected access token".to_string(),
                }),
            ));
        }

        // Parse user ID
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(AuthError {
                    error: "INVALID_TOKEN".to_string(),
                    message: "Invalid user ID in token".to_string(),
                }),
            )
        })?;

        Ok(AuthUser {
            user_id,
            email: claims.email.clone(),
            claims,
        })
    }
}
