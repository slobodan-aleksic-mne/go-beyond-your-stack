# Multi-stage build: one image serving the API and the built React app on port 8080.

# 1. Frontend
FROM node:22-alpine AS web
WORKDIR /web
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# 2. Backend (uses committed .sqlx/ data, so no database is needed at build time)
FROM rust:1-bookworm AS api
WORKDIR /app
ENV SQLX_OFFLINE=true
COPY backend/ ./
RUN cargo build --release --locked

# 3. Runtime
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 app
WORKDIR /app
COPY --from=api /app/target/release/backend /usr/local/bin/backend
COPY --from=api /app/seed ./seed
COPY --from=web /web/dist ./static
ENV PORT=8080 STATIC_DIR=/app/static SEED_DIR=/app/seed
USER app
EXPOSE 8080
CMD ["backend"]
