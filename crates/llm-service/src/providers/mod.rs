//! LLM providers module
//!
//! Modular LLM provider system supporting:
//! - Ollama (local, free - default)
//! - Groq (fast cloud, Llama 3.3)
//! - OpenAI (GPT-4, GPT-3.5)
//! - Anthropic (Claude 3)
//!
//! To switch providers, set the LLM_PROVIDER environment variable:
//! - "ollama" (default) - requires Ollama running locally
//! - "groq" - requires GROQ_API_KEY (fast, free tier available!)
//! - "openai" - requires OPENAI_API_KEY
//! - "anthropic" - requires ANTHROPIC_API_KEY

mod anthropic;
mod groq;
mod ollama;
mod openai;
mod traits;

pub use anthropic::{AnthropicConfig, AnthropicProvider};
pub use groq::{GroqConfig, GroqProvider};
pub use ollama::{OllamaConfig, OllamaProvider};
pub use openai::{OpenAIConfig, OpenAIProvider};
pub use traits::*;

use std::sync::Arc;

/// Supported LLM providers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmProviderType {
    Ollama,
    Groq,
    OpenAI,
    Anthropic,
}

impl Default for LlmProviderType {
    fn default() -> Self {
        Self::Ollama
    }
}

impl std::str::FromStr for LlmProviderType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ollama" => Ok(Self::Ollama),
            "groq" | "llama" => Ok(Self::Groq),
            "openai" | "gpt" | "gpt4" => Ok(Self::OpenAI),
            "anthropic" | "claude" => Ok(Self::Anthropic),
            _ => Err(format!(
                "Unknown provider: {}. Use 'ollama', 'groq', 'openai', or 'anthropic'",
                s
            )),
        }
    }
}

/// Create an LLM provider based on environment configuration
///
/// # Environment Variables
/// - `LLM_PROVIDER`: Provider type ("ollama", "groq", "openai", "anthropic")
/// - For Ollama: `OLLAMA_URL`, `OLLAMA_MODEL`
/// - For Groq: `GROQ_API_KEY`, `GROQ_MODEL`
/// - For OpenAI: `OPENAI_API_KEY`, `OPENAI_MODEL`
/// - For Anthropic: `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`
pub fn create_provider_from_env() -> Result<(Arc<dyn LlmProvider>, String), String> {
    let provider_type = std::env::var("LLM_PROVIDER")
        .unwrap_or_else(|_| "ollama".to_string())
        .parse::<LlmProviderType>()?;

    match provider_type {
        LlmProviderType::Ollama => {
            let config = OllamaConfig::from_env();
            let model = config.default_model.clone();
            Ok((Arc::new(OllamaProvider::new(config)), model))
        }
        LlmProviderType::Groq => {
            let config =
                GroqConfig::from_env().ok_or_else(|| "GROQ_API_KEY not set".to_string())?;
            let model = config.default_model.clone();
            Ok((Arc::new(GroqProvider::new(config)), model))
        }
        LlmProviderType::OpenAI => {
            let config =
                OpenAIConfig::from_env().ok_or_else(|| "OPENAI_API_KEY not set".to_string())?;
            let model = config.default_model.clone();
            Ok((Arc::new(OpenAIProvider::new(config)), model))
        }
        LlmProviderType::Anthropic => {
            let config = AnthropicConfig::from_env()
                .ok_or_else(|| "ANTHROPIC_API_KEY not set".to_string())?;
            let model = config.default_model.clone();
            Ok((Arc::new(AnthropicProvider::new(config)), model))
        }
    }
}

/// Unified LLM Service that manages multiple providers
pub struct LlmService {
    /// Current active provider
    provider: Arc<dyn LlmProvider>,
    /// Current model
    model: String,
    /// Fallback provider (typically Ollama for local inference)
    fallback: Option<Arc<dyn LlmProvider>>,
    fallback_model: Option<String>,
}

impl LlmService {
    /// Create a new LLM service with the specified provider
    pub fn new(provider: Arc<dyn LlmProvider>, model: String) -> Self {
        Self {
            provider,
            model,
            fallback: None,
            fallback_model: None,
        }
    }

    /// Create from environment configuration
    pub fn from_env() -> Result<Self, String> {
        let (provider, model) = create_provider_from_env()?;

        // Set up Ollama as fallback if we're using a cloud provider
        let provider_type = std::env::var("LLM_PROVIDER").unwrap_or_default();
        let fallback = if provider_type != "ollama" && !provider_type.is_empty() {
            let config = OllamaConfig::from_env();
            Some((
                Arc::new(OllamaProvider::new(config.clone())) as Arc<dyn LlmProvider>,
                config.default_model,
            ))
        } else {
            None
        };

        Ok(Self {
            provider,
            model,
            fallback: fallback.as_ref().map(|(p, _)| p.clone()),
            fallback_model: fallback.map(|(_, m)| m),
        })
    }

    /// Get the current provider name
    pub fn provider_name(&self) -> &str {
        self.provider.name()
    }

    /// Get the current model
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Chat with the LLM
    pub async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        options: GenerateOptions,
    ) -> LlmResult<ChatResponse> {
        // Try primary provider first
        match self
            .provider
            .chat(&self.model, messages.clone(), options.clone())
            .await
        {
            Ok(response) => Ok(response),
            Err(e) => {
                // If primary fails and we have a fallback, try it
                if let (Some(fallback), Some(fallback_model)) =
                    (&self.fallback, &self.fallback_model)
                {
                    tracing::warn!(
                        "Primary provider {} failed: {}. Falling back to {}",
                        self.provider.name(),
                        e,
                        fallback.name()
                    );
                    fallback.chat(fallback_model, messages, options).await
                } else {
                    Err(e)
                }
            }
        }
    }

    /// Chat with streaming
    pub async fn chat_stream(
        &self,
        messages: Vec<ChatMessage>,
        options: GenerateOptions,
    ) -> LlmResult<tokio::sync::mpsc::Receiver<LlmResult<String>>> {
        self.provider
            .chat_stream(&self.model, messages, options)
            .await
    }

    /// List available models
    pub async fn list_models(&self) -> LlmResult<Vec<String>> {
        self.provider.list_models().await
    }

    /// Switch to a different provider
    pub fn switch_provider(&mut self, provider: Arc<dyn LlmProvider>, model: String) {
        self.provider = provider;
        self.model = model;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_type_parsing() {
        assert_eq!(
            "ollama".parse::<LlmProviderType>().unwrap(),
            LlmProviderType::Ollama
        );
        assert_eq!(
            "openai".parse::<LlmProviderType>().unwrap(),
            LlmProviderType::OpenAI
        );
        assert_eq!(
            "gpt4".parse::<LlmProviderType>().unwrap(),
            LlmProviderType::OpenAI
        );
        assert_eq!(
            "anthropic".parse::<LlmProviderType>().unwrap(),
            LlmProviderType::Anthropic
        );
        assert_eq!(
            "claude".parse::<LlmProviderType>().unwrap(),
            LlmProviderType::Anthropic
        );
    }
}
