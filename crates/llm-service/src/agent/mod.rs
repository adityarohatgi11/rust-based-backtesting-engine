//! Trading agent with tool use

use std::sync::Arc;
use uuid::Uuid;

use crate::providers::{
    ChatMessage, ChatResponse, GenerateOptions, LlmProvider, LlmResult, ToolDefinition,
};
use crate::tools::{market, orders, portfolio, ToolResult, TradingTool};

const TRADING_SYSTEM_PROMPT: &str = r#"You are a helpful AI trading assistant for a stock and cryptocurrency trading platform. You can help users with:

1. **Market Information**: Get real-time quotes, analyze stocks, and provide market news
2. **Portfolio Management**: View portfolio value, positions, and performance
3. **Trading**: Help users place and manage orders (always require confirmation for trades)

## Important Guidelines:
- Always be helpful and provide clear, concise information
- When discussing trades, remind users this is paper trading only
- Never provide financial advice - only information and analysis
- Always get user confirmation before placing any orders
- Be transparent about your capabilities and limitations

## Available Tools:
You have access to tools to get market data, portfolio information, and manage orders. Use them when users ask about specific stocks, their portfolio, or want to trade.

Remember: Safety first! This is a paper trading platform for learning and testing strategies."#;

/// Trading agent that uses LLM with tools
pub struct TradingAgent {
    provider: Arc<dyn LlmProvider>,
    model: String,
    conversation_history: Vec<ChatMessage>,
    user_id: Uuid,
}

impl TradingAgent {
    /// Create a new trading agent
    pub fn new(provider: Arc<dyn LlmProvider>, model: String, user_id: Uuid) -> Self {
        let mut history = Vec::new();
        history.push(ChatMessage::system(TRADING_SYSTEM_PROMPT));

        Self {
            provider,
            model,
            conversation_history: history,
            user_id,
        }
    }

    /// Process a user message and get a response
    pub async fn chat(&mut self, user_message: &str) -> LlmResult<String> {
        // Add user message to history
        self.conversation_history
            .push(ChatMessage::user(user_message));

        // Build tool definitions
        let tools: Vec<ToolDefinition> = TradingTool::all()
            .iter()
            .map(|t| ToolDefinition {
                name: t.name().to_string(),
                description: t.description().to_string(),
                parameters: t.parameters(),
            })
            .collect();

        // Call LLM
        let response = self
            .provider
            .chat(
                &self.model,
                self.conversation_history.clone(),
                GenerateOptions {
                    temperature: Some(0.7),
                    max_tokens: Some(2048),
                    tools: Some(tools),
                    ..Default::default()
                },
            )
            .await?;

        // Process tool calls if any
        let final_response = if !response.tool_calls.is_empty() {
            self.process_tool_calls(response).await?
        } else {
            response.content
        };

        // Add assistant response to history
        self.conversation_history
            .push(ChatMessage::assistant(&final_response));

        Ok(final_response)
    }

    /// Process tool calls from the LLM
    async fn process_tool_calls(&mut self, response: ChatResponse) -> LlmResult<String> {
        let mut tool_results = Vec::new();

        for tool_call in &response.tool_calls {
            let result = self
                .execute_tool(&tool_call.name, &tool_call.arguments)
                .await;
            tool_results.push((tool_call.id.clone(), result));
        }

        // Add tool results to conversation
        for (tool_id, result) in &tool_results {
            self.conversation_history.push(ChatMessage::tool(
                serde_json::to_string(&result).unwrap_or_default(),
                tool_id,
            ));
        }

        // Get final response from LLM with tool results
        let final_response = self
            .provider
            .chat(
                &self.model,
                self.conversation_history.clone(),
                GenerateOptions {
                    temperature: Some(0.7),
                    max_tokens: Some(2048),
                    ..Default::default()
                },
            )
            .await?;

        Ok(final_response.content)
    }

    /// Execute a tool by name
    async fn execute_tool(&self, name: &str, arguments: &str) -> ToolResult {
        let args: serde_json::Value = serde_json::from_str(arguments).unwrap_or_default();

        match name {
            "get_quote" => {
                let symbol = args["symbol"].as_str().unwrap_or("AAPL");
                market::get_quote(symbol).await
            }
            "get_portfolio" => portfolio::get_portfolio().await,
            "get_positions" => portfolio::get_positions().await,
            "get_order_history" => {
                let limit = args["limit"].as_i64().map(|l| l as i32);
                portfolio::get_order_history(limit).await
            }
            "place_order" => {
                let request = orders::OrderRequest {
                    symbol: args["symbol"].as_str().unwrap_or("").to_string(),
                    side: args["side"].as_str().unwrap_or("buy").to_string(),
                    quantity: args["quantity"].as_f64().unwrap_or(0.0),
                    order_type: args["order_type"].as_str().map(|s| s.to_string()),
                    limit_price: args["limit_price"].as_f64(),
                };
                orders::place_order(request).await
            }
            "cancel_order" => {
                let order_id = args["order_id"].as_str().unwrap_or("");
                orders::cancel_order(order_id).await
            }
            "get_market_news" => {
                let symbol = args["symbol"].as_str();
                market::get_market_news(symbol).await
            }
            "analyze_stock" => {
                let symbol = args["symbol"].as_str().unwrap_or("AAPL");
                market::analyze_stock(symbol).await
            }
            _ => ToolResult::error(format!("Unknown tool: {}", name)),
        }
    }

    /// Clear conversation history
    pub fn clear_history(&mut self) {
        self.conversation_history.clear();
        self.conversation_history
            .push(ChatMessage::system(TRADING_SYSTEM_PROMPT));
    }

    /// Get conversation history
    pub fn history(&self) -> &[ChatMessage] {
        &self.conversation_history
    }
}
