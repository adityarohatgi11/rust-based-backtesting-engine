//! Chat API routes

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post, delete},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{extractors::AuthUser, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(send_message))
        .route("/session", get(get_session))
        .route("/session", delete(clear_session))
        .route("/history", get(get_history))
}

/// Chat message request
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub message: String,
}

/// Chat message response
#[derive(Debug, Serialize)]
pub struct ChatMessageResponse {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

/// Chat response
#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub session_id: String,
    pub message: ChatMessageResponse,
}

/// Session info
#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub session_id: String,
    pub created_at: String,
    pub message_count: usize,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// Send a chat message
async fn send_message(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Get or create session
    let session_id = state.chat_manager.get_or_create_session(user.user_id).await;

    // Send message to agent
    let response = state
        .chat_manager
        .send_message(session_id, &req.message)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "CHAT_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    Ok(Json(ChatResponse {
        session_id: session_id.to_string(),
        message: ChatMessageResponse {
            role: "assistant".to_string(),
            content: response,
            timestamp: chrono::Utc::now().to_rfc3339(),
        },
    }))
}

/// Get current session info
async fn get_session(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<SessionInfo>, (StatusCode, Json<ErrorResponse>)> {
    let session_id = state.chat_manager.get_or_create_session(user.user_id).await;

    Ok(Json(SessionInfo {
        session_id: session_id.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        message_count: 0, // Would need to track this in the session
    }))
}

/// Clear session history
async fn clear_session(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    let session_id = state.chat_manager.get_or_create_session(user.user_id).await;

    state
        .chat_manager
        .clear_session(session_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "CLEAR_ERROR".to_string(),
                    message: e.to_string(),
                }),
            )
        })?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Session cleared"
    })))
}

/// Get chat history
async fn get_history(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<ChatMessageResponse>>, (StatusCode, Json<ErrorResponse>)> {
    // For now, return empty - would need to track history in session
    Ok(Json(vec![]))
}
