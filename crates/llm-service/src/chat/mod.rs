//! Chat session management

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::agent::TradingAgent;
use crate::providers::LlmProvider;

/// Chat session for a user
pub struct ChatSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub agent: TradingAgent,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
}

/// Chat session manager
pub struct ChatManager {
    sessions: Arc<RwLock<HashMap<Uuid, ChatSession>>>,
    provider: Arc<dyn LlmProvider>,
    model: String,
}

impl ChatManager {
    pub fn new(provider: Arc<dyn LlmProvider>, model: String) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            provider,
            model,
        }
    }

    /// Get or create a session for a user
    pub async fn get_or_create_session(&self, user_id: Uuid) -> Uuid {
        let mut sessions = self.sessions.write().await;

        // Check if user already has an active session
        for (session_id, session) in sessions.iter() {
            if session.user_id == user_id {
                return *session_id;
            }
        }

        // Create new session
        let session_id = Uuid::new_v4();
        let agent = TradingAgent::new(self.provider.clone(), self.model.clone(), user_id);

        sessions.insert(
            session_id,
            ChatSession {
                id: session_id,
                user_id,
                agent,
                created_at: chrono::Utc::now(),
                last_activity: chrono::Utc::now(),
            },
        );

        session_id
    }

    /// Send a message in a session
    pub async fn send_message(&self, session_id: Uuid, message: &str) -> Result<String, ChatError> {
        let mut sessions = self.sessions.write().await;

        let session = sessions
            .get_mut(&session_id)
            .ok_or(ChatError::SessionNotFound)?;

        session.last_activity = chrono::Utc::now();

        session
            .agent
            .chat(message)
            .await
            .map_err(|e| ChatError::LlmError(e.to_string()))
    }

    /// Clear a session's history
    pub async fn clear_session(&self, session_id: Uuid) -> Result<(), ChatError> {
        let mut sessions = self.sessions.write().await;

        let session = sessions
            .get_mut(&session_id)
            .ok_or(ChatError::SessionNotFound)?;

        session.agent.clear_history();
        Ok(())
    }

    /// Delete a session
    pub async fn delete_session(&self, session_id: Uuid) {
        let mut sessions = self.sessions.write().await;
        sessions.remove(&session_id);
    }

    /// Clean up old sessions (older than duration)
    pub async fn cleanup_old_sessions(&self, max_age: chrono::Duration) {
        let mut sessions = self.sessions.write().await;
        let cutoff = chrono::Utc::now() - max_age;

        sessions.retain(|_, session| session.last_activity > cutoff);
    }
}

/// Chat errors
#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    #[error("Session not found")]
    SessionNotFound,

    #[error("LLM error: {0}")]
    LlmError(String),
}
