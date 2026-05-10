use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub username: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Login {
        username: String,
        password_hash: String,
    },
    Join { 
        username: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
    },
    Message { content: String },
    Leave,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    LoginSuccess {
        user_id: String,
        username: String,
        public_key: String,
    },
    History { messages: Vec<Message> },
    Message(Message),
    UserJoined { 
        username: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
    },
    UserLeft { username: String },
    PublicKeys { keys: Vec<UserPublicKey> },
    Error { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublicKey {
    pub username: String,
    pub public_key: String,
}
