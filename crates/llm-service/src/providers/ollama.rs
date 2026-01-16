//! Ollama LLM provider
//!
//! Free, local LLM inference with models like Llama 3, Mistral, etc.
//! Docs: https://github.com/ollama/ollama/blob/main/docs/api.md

use async_trait::async_trait;
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use super::traits::{
    ChatMessage, ChatResponse, ChatRole, GenerateOptions, LlmError, LlmProvider, LlmResult,
    TokenUsage, ToolCall, ToolDefinition,
};

const DEFAULT_OLLAMA_URL: &str = "http://localhost:11434";

/// Ollama provider configuration
#[derive(Debug, Clone)]
pub struct OllamaConfig {
    pub base_url: String,
    pub default_model: String,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_OLLAMA_URL.to_string(),
            default_model: "llama3.2".to_string(),
        }
    }
}

impl OllamaConfig {
    pub fn from_env() -> Self {
        Self {
            base_url: std::env::var("OLLAMA_URL")
                .unwrap_or_else(|_| DEFAULT_OLLAMA_URL.to_string()),
            default_model: std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "llama3.2".to_string()),
        }
    }
}

/// Ollama LLM provider
pub struct OllamaProvider {
    client: Client,
    config: OllamaConfig,
}

impl OllamaProvider {
    pub fn new(config: OllamaConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// Create with default config from environment
    pub fn from_env() -> Self {
        Self::new(OllamaConfig::from_env())
    }

    /// Get the default model name
    pub fn default_model(&self) -> &str {
        &self.config.default_model
    }

    /// Build chat prompt for non-chat models
    fn build_prompt(messages: &[ChatMessage]) -> String {
        let mut prompt = String::new();

        for msg in messages {
            match msg.role {
                ChatRole::System => {
                    prompt.push_str(&format!("System: {}\n\n", msg.content));
                }
                ChatRole::User => {
                    prompt.push_str(&format!("User: {}\n\n", msg.content));
                }
                ChatRole::Assistant => {
                    prompt.push_str(&format!("Assistant: {}\n\n", msg.content));
                }
                ChatRole::Tool => {
                    prompt.push_str(&format!("Tool Result: {}\n\n", msg.content));
                }
            }
        }

        prompt.push_str("Assistant: ");
        prompt
    }
}

#[async_trait]
impl LlmProvider for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }

    async fn list_models(&self) -> LlmResult<Vec<String>> {
        let url = format!("{}/api/tags", self.config.base_url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| LlmError::ConnectionError(e.to_string()))?;

        let data: OllamaTagsResponse = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        Ok(data.models.into_iter().map(|m| m.name).collect())
    }

    async fn chat(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        options: GenerateOptions,
    ) -> LlmResult<ChatResponse> {
        let url = format!("{}/api/chat", self.config.base_url);

        let ollama_messages: Vec<OllamaMessage> = messages
            .iter()
            .map(|m| OllamaMessage {
                role: match m.role {
                    ChatRole::System => "system".to_string(),
                    ChatRole::User => "user".to_string(),
                    ChatRole::Assistant => "assistant".to_string(),
                    ChatRole::Tool => "tool".to_string(),
                },
                content: m.content.clone(),
            })
            .collect();

        let request = OllamaChatRequest {
            model: model.to_string(),
            messages: ollama_messages,
            stream: false,
            options: OllamaOptions {
                temperature: options.temperature,
                num_predict: options.max_tokens.map(|t| t as i32),
                top_p: options.top_p,
                stop: options.stop,
            },
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| LlmError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(LlmError::InvalidResponse(format!(
                "Status {}: {}",
                status, text
            )));
        }

        let data: OllamaChatResponse = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        Ok(ChatResponse {
            content: data.message.content,
            finish_reason: Some(if data.done { "stop" } else { "length" }.to_string()),
            tool_calls: Vec::new(), // Ollama doesn't support tool calling yet
            tokens_used: Some(TokenUsage {
                prompt_tokens: data.prompt_eval_count.unwrap_or(0),
                completion_tokens: data.eval_count.unwrap_or(0),
                total_tokens: data.prompt_eval_count.unwrap_or(0) + data.eval_count.unwrap_or(0),
            }),
        })
    }

    async fn chat_stream(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        options: GenerateOptions,
    ) -> LlmResult<mpsc::Receiver<LlmResult<String>>> {
        // For simplicity, we'll use non-streaming and send the result in one chunk
        // This avoids the bytes_stream compilation issue
        let (tx, rx) = mpsc::channel(100);

        // Clone what we need for the spawned task
        let model = model.to_string();
        let url = format!("{}/api/chat", self.config.base_url);
        let client = self.client.clone();

        let ollama_messages: Vec<OllamaMessage> = messages
            .iter()
            .map(|m| OllamaMessage {
                role: match m.role {
                    ChatRole::System => "system".to_string(),
                    ChatRole::User => "user".to_string(),
                    ChatRole::Assistant => "assistant".to_string(),
                    ChatRole::Tool => "tool".to_string(),
                },
                content: m.content.clone(),
            })
            .collect();

        let request = OllamaChatRequest {
            model,
            messages: ollama_messages,
            stream: false, // Use non-streaming for simplicity
            options: OllamaOptions {
                temperature: options.temperature,
                num_predict: options.max_tokens.map(|t| t as i32),
                top_p: options.top_p,
                stop: options.stop,
            },
        };

        tokio::spawn(async move {
            match client.post(&url).json(&request).send().await {
                Ok(response) => match response.json::<OllamaChatResponse>().await {
                    Ok(data) => {
                        let _ = tx.send(Ok(data.message.content)).await;
                    }
                    Err(e) => {
                        let _ = tx.send(Err(LlmError::InvalidResponse(e.to_string()))).await;
                    }
                },
                Err(e) => {
                    let _ = tx.send(Err(LlmError::ConnectionError(e.to_string()))).await;
                }
            }
        });

        Ok(rx)
    }
}

// Ollama API types
#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
    modified_at: String,
    size: u64,
}

#[derive(Debug, Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
    options: OllamaOptions,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_predict: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    model: String,
    message: OllamaMessage,
    done: bool,
    #[serde(default)]
    prompt_eval_count: Option<u32>,
    #[serde(default)]
    eval_count: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct OllamaStreamChunk {
    model: String,
    message: OllamaMessage,
    done: bool,
}

impl Default for OllamaProvider {
    fn default() -> Self {
        Self::from_env()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = OllamaConfig::default();
        assert_eq!(config.base_url, DEFAULT_OLLAMA_URL);
    }

    #[test]
    fn test_build_prompt() {
        let messages = vec![
            ChatMessage::system("You are a trading assistant."),
            ChatMessage::user("What is BTC price?"),
        ];
        let prompt = OllamaProvider::build_prompt(&messages);
        assert!(prompt.contains("System:"));
        assert!(prompt.contains("User:"));
    }
}
