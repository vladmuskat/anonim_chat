use async_nats::Client;
use std::sync::Arc;

pub struct NatsClient {
    client: Client,
}

impl NatsClient {
    pub async fn new(url: &str) -> anyhow::Result<Self> {
        let client = async_nats::connect(url).await?;
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Publish a message to the chat topic
    pub async fn publish_message(&self, message: String) -> Result<(), async_nats::Error> {
        self.client
            .publish("chat.messages", message.into_bytes().into())
            .await?;
        Ok(())
    }

    /// Subscribe to chat messages
    pub async fn subscribe_messages(&self) -> anyhow::Result<async_nats::Subscriber> {
        Ok(self.client.subscribe("chat.messages").await?)
    }
}

pub type SharedNatsClient = Arc<NatsClient>;
