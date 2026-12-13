# Stage 1: Build Rust WASM Frontend
FROM rust:1-slim AS frontend-builder
RUN apt-get update && apt-get install -y curl tar && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown \
    && curl -L https://github.com/trunk-rs/trunk/releases/download/v0.21.1/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xz -C /usr/local/bin
WORKDIR /app/frontend
COPY frontend/ .
RUN trunk build --release

# Stage 2: Build Rust Axum Backend
FROM rust:1-slim AS backend-builder
WORKDIR /app/backend
COPY backend/ .
RUN cargo build --release

# Stage 3: Runtime Image
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend-builder /app/backend/target/release/rustcord-backend /app/rustcord-backend
COPY --from=frontend-builder /app/frontend/dist /app/dist
EXPOSE 3000
CMD ["/app/rustcord-backend"]
