//! LLM service for AI trading assistant
//!
//! Provides:
//! - Provider abstraction for multiple LLM backends (Ollama, Groq, OpenAI, Anthropic)
//! - Trading agent with tool use
//! - Chat API with streaming support
//!
//! ## Switching Providers
//! Set `LLM_PROVIDER` environment variable:
//! - "ollama" (default) - Local Ollama at http://localhost:11434
//! - "groq" - Fast cloud inference, requires GROQ_API_KEY
//! - "openai" - Requires OPENAI_API_KEY
//! - "anthropic" - Requires ANTHROPIC_API_KEY

pub mod agent;
pub mod chat;
pub mod providers;
pub mod tools;

// Re-export commonly used types from providers
pub use providers::{
    create_provider_from_env,
    AnthropicConfig,
    AnthropicProvider,
    ChatMessage,
    ChatResponse,
    ChatRole,
    GenerateOptions,
    GroqConfig,
    GroqProvider,
    LlmError,
    // Traits and types
    LlmProvider,
    LlmProviderType,
    LlmResult,
    // Service
    LlmService,
    OllamaConfig,
    // Providers
    OllamaProvider,
    OpenAIConfig,
    OpenAIProvider,
    TokenUsage,
    ToolCall,
    ToolDefinition,
};

pub use agent::TradingAgent;
