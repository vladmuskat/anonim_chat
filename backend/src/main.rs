mod db;
mod handlers;
mod models;
mod nats_client;
mod protocol;
mod user_auth;

use axum::{
    routing::get,
    Router,
};
use handlers::{websocket_handler, AppState};
use sqlx::postgres::PgPoolOptions;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    // Load environment variables
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/anonim_chat".to_string());
    let nats_url = std::env::var("NATS_URL")
        .unwrap_or_else(|_| "nats://localhost:4222".to_string());
    let server_host = std::env::var("SERVER_HOST")
        .unwrap_or_else(|_| "0.0.0.0".to_string());
    let server_port = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string());

    info!("Connecting to database: {}", database_url);
    
    // Connect to PostgreSQL
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    info!("Running database migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    info!("Connected to database");

    // Connect to NATS
    info!("Connecting to NATS: {}", nats_url);
    let nats_client = nats_client::NatsClient::new(&nats_url).await?;
    info!("Connected to NATS");

    // Create broadcast channel for WebSocket messages
    let (tx, _rx) = broadcast::channel(100);

    // Create shared state
    let state = Arc::new(AppState {
        db: db::Database::new(pool),
        nats: Arc::new(nats_client),
        tx,
        public_keys: Arc::new(RwLock::new(HashMap::new())),
    });

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/health", get(health_check))
        .layer(cors)
        .with_state(state);

    // Start server
    let addr = format!("{}:{}", server_host, server_port);
    info!("Starting server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}
