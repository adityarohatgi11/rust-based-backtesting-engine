//! Anthropic LLM provider
//!
//! Supports Claude 3 Opus, Sonnet, Haiku and other Claude models.
//! Docs: https://docs.anthropic.com/en/api

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use super::traits::{
    ChatMessage, ChatResponse, ChatRole, GenerateOptions, LlmError, LlmProvider, LlmResult,
    TokenUsage, ToolCall, ToolDefinition,
};

const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1";
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Anthropic provider configuration
#[derive(Debug, Clone)]
pub struct AnthropicConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
}

impl AnthropicConfig {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: ANTHROPIC_API_URL.to_string(),
            default_model: "claude-3-sonnet-20240229".to_string(),
        }
    }

    pub fn from_env() -> Option<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY").ok()?;
        Some(Self {
            api_key,
            base_url: std::env::var("ANTHROPIC_BASE_URL")
                .unwrap_or_else(|_| ANTHROPIC_API_URL.to_string()),
            default_model: std::env::var("ANTHROPIC_MODEL")
                .unwrap_or_else(|_| "claude-3-sonnet-20240229".to_string()),
        })
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = model.into();
        self
    }
}

/// Anthropic LLM provider
pub struct AnthropicProvider {
    client: Client,
    config: AnthropicConfig,
}

impl AnthropicProvider {
    pub fn new(config: AnthropicConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    pub fn from_env() -> Option<Self> {
        AnthropicConfig::from_env().map(Self::new)
    }

    pub fn default_model(&self) -> &str {
        &self.config.default_model
    }
}

// Anthropic API types
#[derive(Debug, Serialize)]
struct AnthropicChatRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_sequences: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<AnthropicTool>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AnthropicMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct AnthropicTool {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct AnthropicChatResponse {
    id: String,
    content: Vec<AnthropicContent>,
    stop_reason: Option<String>,
    usage: AnthropicUsage,
}

#[derive(Debug, Deserialize)]
struct AnthropicContent {
    #[serde(rename = "type")]
    content_type: String,
    text: Option<String>,
    id: Option<String>,
    name: Option<String>,
    input: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct AnthropicUsage {
    input_tokens: u32,
    output_tokens: u32,
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }

    async fn list_models(&self) -> LlmResult<Vec<String>> {
        // Anthropic doesn't have a models endpoint, return known models
        Ok(vec![
            "claude-3-opus-20240229".to_string(),
            "claude-3-sonnet-20240229".to_string(),
            "claude-3-haiku-20240307".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
        ])
    }

    async fn chat(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        options: GenerateOptions,
    ) -> LlmResult<ChatResponse> {
        // Extract system message if present
        let system_message = messages
            .iter()
            .find(|m| matches!(m.role, ChatRole::System))
            .map(|m| m.content.clone());

        // Convert messages (exclude system message as it goes in separate field)
        let anthropic_messages: Vec<AnthropicMessage> = messages
            .iter()
            .filter(|m| !matches!(m.role, ChatRole::System))
            .map(|m| AnthropicMessage {
                role: match m.role {
                    ChatRole::User | ChatRole::Tool => "user".to_string(),
                    ChatRole::Assistant => "assistant".to_string(),
                    ChatRole::System => unreachable!(),
                },
                content: m.content.clone(),
            })
            .collect();

        let tools = options.tools.map(|tools| {
            tools
                .into_iter()
                .map(|t| AnthropicTool {
                    name: t.name,
                    description: t.description,
                    input_schema: t.parameters,
                })
                .collect()
        });

        let request = AnthropicChatRequest {
            model: model.to_string(),
            messages: anthropic_messages,
            max_tokens: options.max_tokens.unwrap_or(4096),
            system: system_message,
            temperature: options.temperature,
            top_p: options.top_p,
            stop_sequences: options.stop,
            tools,
        };

        let response = self
            .client
            .post(format!("{}/messages", self.config.base_url))
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| LlmError::ConnectionError(e.to_string()))?;

        if response.status() == 429 {
            return Err(LlmError::RateLimitExceeded);
        }

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(LlmError::ConnectionError(format!(
                "API error {}: {}",
                status, body
            )));
        }

        let chat_response: AnthropicChatResponse = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        // Extract text content and tool calls
        let mut content = String::new();
        let mut tool_calls = Vec::new();

        for block in chat_response.content {
            match block.content_type.as_str() {
                "text" => {
                    if let Some(text) = block.text {
                        content.push_str(&text);
                    }
                }
                "tool_use" => {
                    if let (Some(id), Some(name), Some(input)) = (block.id, block.name, block.input)
                    {
                        tool_calls.push(ToolCall {
                            id,
                            name,
                            arguments: serde_json::to_string(&input).unwrap_or_default(),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(ChatResponse {
            content,
            finish_reason: chat_response.stop_reason,
            tool_calls,
            tokens_used: Some(TokenUsage {
                prompt_tokens: chat_response.usage.input_tokens,
                completion_tokens: chat_response.usage.output_tokens,
                total_tokens: chat_response.usage.input_tokens + chat_response.usage.output_tokens,
            }),
        })
    }

    async fn chat_stream(
        &self,
        _model: &str,
        _messages: Vec<ChatMessage>,
        _options: GenerateOptions,
    ) -> LlmResult<mpsc::Receiver<LlmResult<String>>> {
        // Streaming implementation would go here
        let (tx, rx) = mpsc::channel(100);
        drop(tx);
        Ok(rx)
    }
}
