use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub room_id: String,
    pub user_id: String,
    pub username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypingState {
    pub user_id: String,
    pub username: String,
    pub content: String,
    pub cursor_position: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketMessage {
    #[serde(rename = "join")]
    Join {
        username: String,
    },
    #[serde(rename = "typing")]
    Typing {
        content: String,
        cursor_position: usize,
    },
    #[serde(rename = "send_message")]
    SendMessage {
        content: String,
    },
    #[serde(rename = "user_joined")]
    UserJoined {
        user_id: String,
        username: String,
    },
    #[serde(rename = "user_typing")]
    UserTyping {
        user_id: String,
        username: String,
        content: String,
        cursor_position: usize,
    },
    #[serde(rename = "user_stopped_typing")]
    UserStoppedTyping {
        user_id: String,
    },
    #[serde(rename = "new_message")]
    NewMessage {
        id: String,
        user_id: String,
        username: String,
        content: String,
        timestamp: i64,
    },
    #[serde(rename = "user_left")]
    UserLeft {
        user_id: String,
        username: String,
    },
}
