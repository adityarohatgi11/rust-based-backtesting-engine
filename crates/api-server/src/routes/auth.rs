//! Authentication routes

use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use auth::{JwtService, PasswordService, UserRole};
use persistence::repositories::user::{CreateUser, UserRepository};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh_token))
}

/// Registration request
#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters"))]
    pub password: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Refresh token request
#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

/// Auth response
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user_id: Uuid,
    pub email: String,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// Register a new user
async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate request
    if let Err(errors) = req.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "VALIDATION_ERROR".to_string(),
                message: format!("{:?}", errors),
            }),
        ));
    }

    // Validate password strength
    if let Err(errors) = PasswordService::validate_strength(&req.password) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "WEAK_PASSWORD".to_string(),
                message: errors.join(", "),
            }),
        ));
    }

    // Check if user already exists
    let user_repo = UserRepository::new(state.db_pool.clone());
    if user_repo
        .find_by_email(&req.email)
        .await
        .unwrap_or(None)
        .is_some()
    {
        return Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "EMAIL_EXISTS".to_string(),
                message: "A user with this email already exists".to_string(),
            }),
        ));
    }

    // Hash password
    let password_hash = PasswordService::hash_password(&req.password).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "INTERNAL_ERROR".to_string(),
                message: "Failed to process password".to_string(),
            }),
        )
    })?;

    // Create user
    let user = user_repo
        .create(CreateUser {
            email: req.email.clone(),
            password_hash,
            first_name: req.first_name,
            last_name: req.last_name,
        })
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    // Generate tokens
    let access_token = state
        .jwt_service
        .create_access_token(user.id, &user.email, UserRole::User)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate token".to_string(),
                }),
            )
        })?;

    let refresh_token = state
        .jwt_service
        .create_refresh_token(user.id, &user.email, UserRole::User)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate refresh token".to_string(),
                }),
            )
        })?;

    Ok(Json(AuthResponse {
        user_id: user.id,
        email: user.email,
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: 900,
    }))
}

/// Login user
async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    let user_repo = UserRepository::new(state.db_pool.clone());

    // Find user
    let user = user_repo
        .find_by_email(&req.email)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "DATABASE_ERROR".to_string(),
                    message: "Database error".to_string(),
                }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "INVALID_CREDENTIALS".to_string(),
                    message: "Invalid email or password".to_string(),
                }),
            )
        })?;

    // Verify password
    let valid =
        PasswordService::verify_password(&req.password, &user.password_hash).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "INTERNAL_ERROR".to_string(),
                    message: "Password verification failed".to_string(),
                }),
            )
        })?;

    if !valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "INVALID_CREDENTIALS".to_string(),
                message: "Invalid email or password".to_string(),
            }),
        ));
    }

    // Generate tokens
    let access_token = state
        .jwt_service
        .create_access_token(user.id, &user.email, UserRole::User)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate token".to_string(),
                }),
            )
        })?;

    let refresh_token = state
        .jwt_service
        .create_refresh_token(user.id, &user.email, UserRole::User)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate refresh token".to_string(),
                }),
            )
        })?;

    Ok(Json(AuthResponse {
        user_id: user.id,
        email: user.email,
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: 900,
    }))
}

/// Refresh access token
async fn refresh_token(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Verify refresh token
    let claims = state
        .jwt_service
        .verify_token(&req.refresh_token)
        .map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "INVALID_TOKEN".to_string(),
                    message: "Invalid or expired refresh token".to_string(),
                }),
            )
        })?;

    if !claims.is_refresh_token() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "INVALID_TOKEN".to_string(),
                message: "Expected refresh token".to_string(),
            }),
        ));
    }

    let user_id = uuid::Uuid::parse_str(&claims.sub).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "INVALID_TOKEN".to_string(),
                message: "Invalid user ID in token".to_string(),
            }),
        )
    })?;

    // Generate new tokens
    let access_token = state
        .jwt_service
        .create_access_token(user_id, &claims.email, claims.role)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate token".to_string(),
                }),
            )
        })?;

    let refresh_token = state
        .jwt_service
        .create_refresh_token(user_id, &claims.email, claims.role)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "TOKEN_ERROR".to_string(),
                    message: "Failed to generate refresh token".to_string(),
                }),
            )
        })?;

    Ok(Json(AuthResponse {
        user_id,
        email: claims.email,
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: 900,
    }))
}
