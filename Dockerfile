# Stage 1: Build Rust WASM Frontend
FROM rust:1.80-slim AS frontend-builder
RUN rustup target add wasm32-unknown-unknown && cargo install trunk --locked
WORKDIR /app/frontend
COPY frontend/ .
RUN trunk build --release

# Stage 2: Build Rust Axum Backend
FROM rust:1.80-slim AS backend-builder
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
