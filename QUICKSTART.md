# Quick Start Guide

## Fastest way to run the chat (Docker)

1. Start infrastructure:
```bash
docker-compose up -d
```

2. Backend will start automatically on `http://localhost:8080`

3. For frontend, you need to build WASM first:
```bash
# Install wasm-pack if not installed
cargo install wasm-pack

# Build frontend
cd frontend
wasm-pack build --target web --out-dir pkg

# Serve frontend (choose one):
python3 -m http.server 8000
# or
npx serve .
```

4. Open `http://localhost:8000` in your browser

## What's running?

- **Backend**: `http://localhost:8080` (WebSocket endpoint: `ws://localhost:8080/ws`)
- **PostgreSQL**: `localhost:5432` (user: postgres, password: postgres, db: anonim_chat)
- **NATS**: `localhost:4222` (monitoring: `http://localhost:8222`)
- **Frontend**: `http://localhost:8000` (after serving)

## Test it

1. Open the frontend in multiple browser tabs
2. Enter different usernames in each tab
3. Send messages and see them appear in real-time across all tabs

## Stop everything

```bash
docker-compose down
```

## Troubleshooting

**Backend fails to start:**
```bash
# Check logs
docker-compose logs backend

# Restart services
docker-compose restart
```

**Frontend WebSocket won't connect:**
- Make sure backend is running: `curl http://localhost:8080/health`
- Check browser console for errors

**Database issues:**
```bash
# Reset database
docker-compose down -v
docker-compose up -d
```
