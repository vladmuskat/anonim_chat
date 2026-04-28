# Use a base image with Rust toolchain (bookworm for GLIBC compatibility)
FROM rust:bookworm AS builder

# Set working directory
WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace files first (for better caching)
COPY Cargo.toml Cargo.lock ./

# Copy backend dependencies
COPY backend/Cargo.toml ./backend/

# Copy backend source
COPY backend/src ./backend/src
COPY backend/migrations ./backend/migrations

# Set working directory to backend
WORKDIR /app/backend

# Build the application
RUN cargo build --release

# Final stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /app/target/release/backend /usr/local/bin/backend

# Expose port
EXPOSE 8080

# Run the application
CMD ["/usr/local/bin/backend"]
