use crate::{
    db::Database,
    models::NewMessage,
    nats_client::SharedNatsClient,
    protocol::{ClientMessage, ServerMessage, UserPublicKey},
};
use axum::{
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};

pub struct AppState {
    pub db: Database,
    pub nats: SharedNatsClient,
    pub tx: broadcast::Sender<String>,
    pub public_keys: Arc<RwLock<HashMap<String, String>>>,
}

pub type SharedState = Arc<AppState>;

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: SharedState) {
    let (mut sender, mut receiver) = socket.split();
    let mut username: Option<String> = None;
    let mut rx = state.tx.subscribe();

    // Spawn task to forward broadcast messages to this client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(WsMessage::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    // Handle incoming messages from client
    let mut recv_task = {
        let state = state.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = receiver.next().await {
                if let WsMessage::Text(text) = msg {
                    match serde_json::from_str::<ClientMessage>(&text) {
                        Ok(client_msg) => {
                            match client_msg {
                                ClientMessage::Login {
                                    username,
                                    password_hash,
                                } => {
                                    info!("Login attempt: {}", username);
                                    
                                    let login_req = crate::user_auth::LoginRequest {
                                        username: username.clone(),
                                        password_hash,
                                    };
                                    
                                    match crate::user_auth::login_user(&state.db.pool, login_req).await {
                                        Ok(response) => {
                                            info!("User logged in: {}", response.username);
                                            let msg = ServerMessage::LoginSuccess {
                                                user_id: response.user_id.to_string(),
                                                username: response.username,
                                                public_key: response.public_key,
                                            };
                                            if let Ok(json) = serde_json::to_string(&msg) {
                                                let _ = state.tx.send(json);
                                            }
                                        }
                                        Err(e) => {
                                            error!("Login failed: {}", e);
                                            let error_msg = ServerMessage::Error {
                                                message: format!("Login failed: {}", e),
                                            };
                                            if let Ok(json) = serde_json::to_string(&error_msg) {
                                                let _ = state.tx.send(json);
                                            }
                                        }
                                    }
                                }
                                ClientMessage::Join { username: user, public_key } => {
                                    info!("User joined: {}", user);
                                    username = Some(user.clone());

                                    // Store public key if provided
                                    if let Some(pk) = public_key.clone() {
                                        let mut keys = state.public_keys.write().await;
                                        keys.insert(user.clone(), pk.clone());
                                        info!("Stored public key for {}", user);
                                    }

                                    // Send recent message history
                                    match state.db.get_recent_messages(50).await {
                                        Ok(messages) => {
                                            let history_msg = ServerMessage::History { messages };
                                            if let Ok(json) = serde_json::to_string(&history_msg) {
                                                let _ = state.tx.send(json);
                                            }
                                        }
                                        Err(e) => {
                                            error!("Failed to get message history: {}", e);
                                        }
                                    }

                                    // Send all public keys to the new user
                                    let keys = state.public_keys.read().await;
                                    let public_keys: Vec<UserPublicKey> = keys
                                        .iter()
                                        .filter(|(username, _)| *username != &user)
                                        .map(|(username, public_key)| UserPublicKey {
                                            username: username.clone(),
                                            public_key: public_key.clone(),
                                        })
                                        .collect();
                                    
                                    if !public_keys.is_empty() {
                                        let keys_msg = ServerMessage::PublicKeys { keys: public_keys };
                                        if let Ok(json) = serde_json::to_string(&keys_msg) {
                                            let _ = state.tx.send(json);
                                        }
                                    }
                                    drop(keys);

                                    // Broadcast user joined with public key
                                    let joined_msg = ServerMessage::UserJoined { 
                                        username: user,
                                        public_key,
                                    };
                                    if let Ok(json) = serde_json::to_string(&joined_msg) {
                                        let _ = state.tx.send(json);
                                    }
                                }
                                ClientMessage::Message { content } => {
                                    if let Some(ref user) = username {
                                        let new_message = NewMessage {
                                            username: user.clone(),
                                            content: content.clone(),
                                        };

                                        // Save to database
                                        match state.db.save_message(new_message).await {
                                            Ok(message) => {
                                                // Publish to NATS
                                                if let Ok(json) = serde_json::to_string(&message) {
                                                    if let Err(e) =
                                                        state.nats.publish_message(json).await
                                                    {
                                                        error!("Failed to publish to NATS: {}", e);
                                                    }
                                                }

                                                // Broadcast to all connected clients
                                                let server_msg = ServerMessage::Message(message);
                                                if let Ok(json) = serde_json::to_string(&server_msg)
                                                {
                                                    let _ = state.tx.send(json);
                                                }
                                            }
                                            Err(e) => {
                                                error!("Failed to save message: {}", e);
                                                let error_msg = ServerMessage::Error {
                                                    message: "Failed to save message".to_string(),
                                                };
                                                if let Ok(json) = serde_json::to_string(&error_msg) {
                                                    let _ = state.tx.send(json);
                                                }
                                            }
                                        }
                                    } else {
                                        warn!("Message received before join");
                                    }
                                }
                                ClientMessage::Leave => {
                                    info!("User left: {:?}", username);
                                    break;
                                }
                            }
                        }
                        Err(e) => {
                            error!("Failed to parse client message: {}", e);
                        }
                    }
                }
            }

            // Broadcast user left and remove public key
            if let Some(user) = username {
                // Remove public key
                let mut keys = state.public_keys.write().await;
                keys.remove(&user);
                info!("Removed public key for {}", user);
                drop(keys);
                
                let left_msg = ServerMessage::UserLeft { username: user };
                if let Ok(json) = serde_json::to_string(&left_msg) {
                    let _ = state.tx.send(json);
                }
            }
        })
    };

    // Wait for either task to finish
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
