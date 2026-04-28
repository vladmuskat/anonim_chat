# Anonymous Chat

Real-time anonymous chat application built with Rust, WebSocket, NATS, and PostgreSQL.

## Architecture

```
┌─────────────┐         WebSocket          ┌──────────────┐
│  Web Client │ ◄─────────────────────────► │ Axum Server  │
│   (WASM)    │                             │  (Backend)   │
└─────────────┘                             └──────┬───────┘
                                                   │
                                            ┌──────┴───────┐
                                            │              │
                                      ┌─────▼─────┐  ┌────▼─────┐
                                      │   NATS    │  │PostgreSQL│
                                      │ (PubSub)  │  │  (Store) │
                                      └───────────┘  └──────────┘
```

## Features

- ✅ Real-time messaging via WebSocket
- ✅ Anonymous chat (no registration required)
- ✅ Message history stored in PostgreSQL
- ✅ NATS for pub/sub messaging
- ✅ Docker Compose for easy deployment
- ✅ NixOS support via flake.nix

## Tech Stack

**Backend:**
- Rust + Axum (WebSocket server)
- NATS (message broker)
- PostgreSQL (message persistence)
- SQLx (database access)

**Frontend:**
- Rust + WASM (WebAssembly)
- Vanilla JS for DOM manipulation
- WebSocket client

## Prerequisites

### Option 1: Docker (Recommended)
- Docker
- Docker Compose

### Option 2: Local Development
- Rust 1.77+
- PostgreSQL 16
- NATS Server
- wasm-pack (for frontend)

### Option 3: NixOS
- Nix with flakes enabled

## Quick Start

### Using Docker Compose

1. Start all services:
```bash
docker-compose up -d
```

2. Backend will be available at `http://localhost:8080`

3. Open `frontend/index.html` in your browser

### Local Development

1. Start PostgreSQL:
```bash
docker run -d -p 5432:5432 -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=anonim_chat postgres:16
```

2. Start NATS:
```bash
docker run -d -p 4222:4222 nats:latest
```

3. Set environment variables:
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/anonim_chat"
export NATS_URL="nats://localhost:4222"
export RUST_LOG="info"
```

4. Run backend:
```bash
cargo run --bin backend
```

5. Build frontend WASM:
```bash
cd frontend
wasm-pack build --target web --out-dir pkg
```

6. Serve frontend:
```bash
# Use any static file server, e.g.:
python3 -m http.server 8000
# Or
npx serve .
```

7. Open `http://localhost:8000` in your browser

### Using NixOS

1. Enter development shell:
```bash
nix develop
```

2. Start infrastructure:
```bash
docker-compose up -d postgres nats
```

3. Run backend:
```bash
cargo run --bin backend
```

4. Build and serve frontend (see steps 5-7 above)

## Project Structure

```
anonim_chat/
├── backend/                    # Rust backend
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── handlers.rs        # WebSocket handlers
│   │   ├── models.rs          # Data models
│   │   ├── db.rs              # PostgreSQL integration
│   │   ├── nats_client.rs     # NATS pub/sub
│   │   └── protocol.rs        # WebSocket protocol
│   ├── migrations/            # SQL migrations
│   ├── Cargo.toml
│   └── Dockerfile
├── frontend/                   # WASM frontend
│   ├── src/
│   │   ├── lib.rs             # Entry point
│   │   ├── models.rs          # Data models
│   │   └── websocket.rs       # WebSocket client
│   ├── index.html             # HTML + CSS
│   └── Cargo.toml
├── docker-compose.yml          # Docker orchestration
├── flake.nix                   # NixOS configuration
└── README.md
```

## WebSocket Protocol

### Client → Server

**Join chat:**
```json
{
  "type": "join",
  "username": "Alice"
}
```

**Send message:**
```json
{
  "type": "message",
  "content": "Hello, world!"
}
```

**Leave chat:**
```json
{
  "type": "leave"
}
```

### Server → Client

**Message history:**
```json
{
  "type": "history",
  "messages": [
    {
      "id": "uuid",
      "username": "Bob",
      "content": "Hi!",
      "timestamp": "2026-04-28T13:00:00Z"
    }
  ]
}
```

**New message:**
```json
{
  "type": "message",
  "id": "uuid",
  "username": "Alice",
  "content": "Hello!",
  "timestamp": "2026-04-28T13:01:00Z"
}
```

**User joined:**
```json
{
  "type": "user_joined",
  "username": "Charlie"
}
```

**User left:**
```json
{
  "type": "user_left",
  "username": "Bob"
}
```

**Error:**
```json
{
  "type": "error",
  "message": "Username already taken"
}
```

## Environment Variables

### Backend

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | `postgresql://postgres:postgres@localhost:5432/anonim_chat` | PostgreSQL connection string |
| `NATS_URL` | `nats://localhost:4222` | NATS server URL |
| `SERVER_HOST` | `0.0.0.0` | Server bind address |
| `SERVER_PORT` | `8080` | Server port |
| `RUST_LOG` | `info` | Log level |

## Development

### Run tests:
```bash
cargo test
```

### Format code:
```bash
cargo fmt
```

### Lint code:
```bash
cargo clippy
```

### Check compilation:
```bash
cargo check
```

## Database Migrations

Migrations are automatically applied on backend startup using SQLx.

Manual migration:
```bash
sqlx migrate run --database-url $DATABASE_URL
```

## Troubleshooting

### Backend won't start
- Check PostgreSQL is running: `docker ps | grep postgres`
- Check NATS is running: `docker ps | grep nats`
- Verify environment variables are set

### Frontend WebSocket connection fails
- Ensure backend is running on port 8080
- Check browser console for errors
- Verify WebSocket URL in `frontend/src/websocket.rs`

### Database connection errors
- Check PostgreSQL credentials
- Ensure database `anonim_chat` exists
- Run migrations: `sqlx migrate run`

## Future Improvements

- [ ] User authentication
- [ ] Multiple chat rooms
- [ ] Private messages
- [ ] Typing indicators
- [ ] File/image sharing
- [ ] Message editing/deletion
- [ ] Search history
- [ ] Desktop notifications
- [ ] Dark/light theme
- [ ] Tauri desktop app wrapper

## License

MIT

## Contributing

Pull requests are welcome!
