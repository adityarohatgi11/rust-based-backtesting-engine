//! WebSocket handler for real-time updates

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::AppState;

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    /// Subscribe to a channel
    Subscribe {
        channel: String,
        symbol: Option<String>,
    },
    /// Unsubscribe from a channel
    Unsubscribe {
        channel: String,
        symbol: Option<String>,
    },
    /// Ping message
    Ping,
    /// Pong response
    Pong,
    /// Error message
    Error { message: String },
    /// Order update
    OrderUpdate { order_id: String, status: String },
    /// Trade executed
    Trade {
        symbol: String,
        price: String,
        quantity: String,
        side: String,
    },
    /// Quote update
    Quote {
        symbol: String,
        bid: String,
        ask: String,
    },
}

/// WebSocket handler
pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    tracing::info!("New WebSocket connection established");

    // Send welcome message
    let welcome = WsMessage::Pong;
    if let Ok(msg) = serde_json::to_string(&welcome) {
        let _ = sender.send(Message::Text(msg)).await;
    }

    // Handle incoming messages
    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Text(text) => {
                if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                    match ws_msg {
                        WsMessage::Ping => {
                            let pong = serde_json::to_string(&WsMessage::Pong).unwrap();
                            let _ = sender.send(Message::Text(pong)).await;
                        }
                        WsMessage::Subscribe { channel, symbol } => {
                            tracing::info!("Subscribed to {} {:?}", channel, symbol);
                            // TODO: Add to subscription list
                        }
                        WsMessage::Unsubscribe { channel, symbol } => {
                            tracing::info!("Unsubscribed from {} {:?}", channel, symbol);
                            // TODO: Remove from subscription list
                        }
                        _ => {}
                    }
                } else {
                    let error = WsMessage::Error {
                        message: "Invalid message format".to_string(),
                    };
                    if let Ok(error_msg) = serde_json::to_string(&error) {
                        let _ = sender.send(Message::Text(error_msg)).await;
                    }
                }
            }
            Message::Ping(data) => {
                let _ = sender.send(Message::Pong(data)).await;
            }
            Message::Close(_) => {
                tracing::info!("WebSocket connection closed");
                break;
            }
            _ => {}
        }
    }

    tracing::info!("WebSocket connection terminated");
}

/// Broadcast message to specific channel subscribers
pub struct WsBroadcaster {
    tx: broadcast::Sender<WsMessage>,
}

impl WsBroadcaster {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1000);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WsMessage> {
        self.tx.subscribe()
    }

    pub fn broadcast(&self, msg: WsMessage) {
        let _ = self.tx.send(msg);
    }
}
