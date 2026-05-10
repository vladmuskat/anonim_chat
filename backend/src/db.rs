use crate::models::{Message, NewMessage};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub struct Database {
    pub pool: PgPool,
}

impl Database {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Save a new message to the database
    pub async fn save_message(&self, new_message: NewMessage) -> Result<Message, sqlx::Error> {
        let message = sqlx::query_as::<_, Message>(
            r#"
            INSERT INTO messages (id, username, content, timestamp)
            VALUES ($1, $2, $3, $4)
            RETURNING id, username, content, timestamp
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&new_message.username)
        .bind(&new_message.content)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await?;

        Ok(message)
    }

    /// Get recent messages (last N messages)
    pub async fn get_recent_messages(&self, limit: i64) -> Result<Vec<Message>, sqlx::Error> {
        let messages = sqlx::query_as::<_, Message>(
            r#"
            SELECT id, username, content, timestamp
            FROM messages
            ORDER BY timestamp DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        // Reverse to get chronological order
        Ok(messages.into_iter().rev().collect())
    }

    /// Get messages since a specific timestamp
    pub async fn get_messages_since(
        &self,
        since: chrono::DateTime<Utc>,
    ) -> Result<Vec<Message>, sqlx::Error> {
        let messages = sqlx::query_as::<_, Message>(
            r#"
            SELECT id, username, content, timestamp
            FROM messages
            WHERE timestamp > $1
            ORDER BY timestamp ASC
            "#,
        )
        .bind(since)
        .fetch_all(&self.pool)
        .await?;

        Ok(messages)
    }
}
