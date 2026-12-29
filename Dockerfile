# Stage 1: Build Preact + Vite SPA
FROM --platform=$BUILDPLATFORM node:22-alpine AS web-builder
WORKDIR /src/web
COPY web/package.json web/package-lock.json* ./
RUN npm ci --no-audit --no-fund
COPY web/ ./
RUN npm run build

# Stage 2: Build ultra-light static Rust binary (musl)
FROM rust:alpine AS rust-builder
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock* ./
# Pre-cache dependencies layer
RUN mkdir -p src web/dist && \
    echo "fn main() {}" > src/main.rs && \
    echo "" > src/lib.rs && \
    touch web/dist/index.html && \
    cargo build --release || true
COPY src/ ./src/
COPY --from=web-builder /src/web/dist ./web/dist
RUN touch src/main.rs src/lib.rs && cargo build --release

# Stage 3: Minimal runtime image (~15-20MB) for Armbian ARM64 & AMD64
FROM alpine:3.21
RUN apk add --no-cache ca-certificates tzdata
WORKDIR /app
COPY --from=rust-builder /src/target/release/frame-of-mind-rs /usr/local/bin/frame-of-mind-rs

ENV DATA_DIR=/data \
    PORT=8080 \
    RUST_LOG=frame_of_mind_rs=info,tower_http=warn

VOLUME ["/data"]
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD wget -qO- http://127.0.0.1:${PORT}/api/health >/dev/null || exit 1

ENTRYPOINT ["/usr/local/bin/frame-of-mind-rs"]
