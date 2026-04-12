# ── Stage 1: build ──────────────────────────────────────────────────────────
FROM rust:1.94-slim AS builder

WORKDIR /app

# Cache dependency compilation separately from source changes
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs \
    && cargo build --release \
    && rm -rf src

# Build the real source
COPY src ./src
# Touch main.rs so cargo knows it changed
RUN touch src/main.rs && cargo build --release

# ── Stage 2: runtime ────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/tarot_mcp /app/tarot_mcp
RUN ln -s /app/tarot_mcp /usr/local/bin/tarot_mcp

EXPOSE 3000

CMD ["/app/tarot_mcp"]
