use axum::extract::ws::{Message, WebSocket};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use tracing;

use crate::{AppState, models::WebSocketMessage};

pub async fn handle_socket(
    socket: WebSocket,
    room_id: String,
    user_id: String,
    state: AppState,
) {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

    {
        let mut peers = state.peers.write().await;
        peers.entry(room_id.clone()).or_default().push(tx.clone());
    }

    // Forward channel messages to websocket
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_tx.send(msg).await.is_err() {
                break;
            }
        }
    });

    let mut username = String::new();

    while let Some(msg) = ws_rx.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("ws receive error: {:?}", e);
                break;
            }
        };

        if let Message::Text(text) = msg {
            if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(&text) {
                match ws_msg {
                    WebSocketMessage::Join { username: u } => {
                        username = u;
                        tracing::info!("User {} joined room {}", username, room_id);

                        broadcast(&state.peers, &room_id, WebSocketMessage::UserJoined {
                            user_id: user_id.clone(),
                            username: username.clone(),
                        }).await;
                    }
                    WebSocketMessage::Typing { content, cursor_position } => {
                        broadcast(&state.peers, &room_id, WebSocketMessage::UserTyping {
                            user_id: user_id.clone(),
                            username: username.clone(),
                            content,
                            cursor_position,
                        }).await;
                    }
                    WebSocketMessage::SendMessage { content } => {
                        let msg_id = uuid::Uuid::new_v4().to_string();
                        let timestamp = Utc::now().timestamp_millis();

                        broadcast(&state.peers, &room_id, WebSocketMessage::NewMessage {
                            id: msg_id,
                            user_id: user_id.clone(),
                            username: username.clone(),
                            content,
                            timestamp,
                        }).await;
                    }
                    _ => {}
                }
            }
        } else if let Message::Close(_) = msg {
            tracing::info!("User {} disconnected from room {}", username, room_id);
            broadcast(&state.peers, &room_id, WebSocketMessage::UserLeft {
                user_id: user_id.clone(),
                username: username.clone(),
            }).await;
            break;
        }
    }

    // Cleanup: stop send task
    send_task.abort();
}

async fn broadcast(peers: &crate::PeerMap, room_id: &str, msg: WebSocketMessage) {
    if let Ok(json) = serde_json::to_string(&msg) {
        let peers_guard = peers.read().await;
        if let Some(subscribers) = peers_guard.get(room_id) {
            for peer in subscribers {
                let _ = peer.send(Message::Text(json.clone()));
            }
        }
    }
}
