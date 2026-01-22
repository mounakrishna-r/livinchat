use axum::{
    extract::{Path, State, ws::WebSocketUpgrade},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use nanoid::nanoid;
use tokio::sync::mpsc::UnboundedSender;

mod models;
mod ws;

use models::*;

pub type RoomMap = Arc<RwLock<HashMap<String, RoomState>>>;
pub type PeerMap = Arc<RwLock<HashMap<String, Vec<UnboundedSender<axum::extract::ws::Message>>>>>;

#[derive(Clone, Debug)]
pub struct RoomState {
    pub room_id: String,
    pub users: Vec<UserSession>,
    pub messages: Vec<ChatMessage>,
}

#[derive(Clone, Debug)]
pub struct UserSession {
    pub id: String,
    pub username: String,
}

#[derive(Clone)]
pub struct AppState {
    pub rooms: RoomMap,
    pub peers: PeerMap,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    let port = std::env::var("PORT").unwrap_or_else(|_| "3001".to_string());

    let state = AppState {
        rooms: Arc::new(RwLock::new(HashMap::new())),
        peers: Arc::new(RwLock::new(HashMap::new())),
    };

    // Build router
    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/rooms", post(create_room))
        .route("/api/rooms/:room_id", get(join_room))
        .route("/ws/:room_id/:user_id", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = match tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind to port {}: {}", port, e);
            std::process::exit(1);
        }
    };

    tracing::info!("🚀 Server running on port {}", port);

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Server error: {}", e);
        std::process::exit(1);
    }
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

async fn create_room(
    State(state): State<AppState>,
) -> (StatusCode, Json<serde_json::Value>) {
    let room_id = nanoid!(8);
    let room = RoomState {
        room_id: room_id.clone(),
        users: Vec::new(),
        messages: Vec::new(),
    };

    let mut rooms = state.rooms.write().await;
    rooms.insert(room_id.clone(), room);

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "room_id": room_id,
            "message": "Room created successfully"
        })),
    )
}

async fn join_room(
    Path(room_id): Path<String>,
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let rooms = state.rooms.read().await;

    if rooms.contains_key(&room_id) {
        Json(serde_json::json!({
            "room_id": room_id,
            "exists": true
        }))
    } else {
        Json(serde_json::json!({
            "room_id": room_id,
            "exists": false,
            "error": "Room not found"
        }))
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Path((room_id, user_id)): Path<(String, String)>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| ws::handle_socket(socket, room_id, user_id, state))
}
