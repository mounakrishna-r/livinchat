use axum::extract::ws::{Message, WebSocket};
use futures::{sink::SinkExt, stream::StreamExt};
use chrono::Utc;

use crate::{AppState, models::WebSocketMessage};

pub async fn handle_socket(
    socket: WebSocket,
    room_id: String,
    user_id: String,
    state: AppState,
) {
    let (mut sender, mut receiver) = socket.split();

    let mut username = String::new();

    while let Some(msg) = receiver.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(_) => break,
        };

        if let Message::Text(text) = msg {
            if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(&text) {
                match ws_msg {
                    WebSocketMessage::Join { username: u } => {
                        username = u;
                        tracing::info!("User {} joined room {}", username, room_id);

                        // Broadcast user joined
                        let join_msg = WebSocketMessage::UserJoined {
                            user_id: user_id.clone(),
                            username: username.clone(),
                        };

                        if let Ok(json) = serde_json::to_string(&join_msg) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                    }
                    WebSocketMessage::Typing {
                        content,
                        cursor_position,
                    } => {
                        // Broadcast typing state
                        let typing_msg = WebSocketMessage::UserTyping {
                            user_id: user_id.clone(),
                            username: username.clone(),
                            content,
                            cursor_position,
                        };

                        if let Ok(json) = serde_json::to_string(&typing_msg) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                    }
                    WebSocketMessage::SendMessage { content } => {
                        let msg_id = uuid::Uuid::new_v4().to_string();
                        let timestamp = Utc::now().timestamp_millis();

                        let new_msg = WebSocketMessage::NewMessage {
                            id: msg_id,
                            user_id: user_id.clone(),
                            username: username.clone(),
                            content,
                            timestamp,
                        };

                        if let Ok(json) = serde_json::to_string(&new_msg) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                    }
                    _ => {}
                }
            }
        } else if let Message::Close(_) = msg {
            tracing::info!("User {} disconnected from room {}", username, room_id);
            break;
        }
    }
}
