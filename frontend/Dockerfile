# Build stage - compile WASM
FROM rust:bookworm AS builder

# Install wasm-pack
RUN cargo install wasm-pack --version 0.12.1

WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY frontend ./frontend
COPY backend ./backend

# Build WASM
WORKDIR /app/frontend
RUN wasm-pack build --target web --out-dir pkg

# Runtime stage - serve with nginx
FROM nginx:alpine

# Copy built WASM files
COPY --from=builder /app/frontend/pkg /usr/share/nginx/html/pkg
COPY --from=builder /app/frontend/index.html /usr/share/nginx/html/

# Copy nginx config
COPY frontend/nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
