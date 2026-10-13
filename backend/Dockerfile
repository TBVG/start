FROM rust:1.98.1-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    postgresql-client \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml ./
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    wget \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 streept \
    && useradd --system --uid 10001 --gid 10001 --home-dir /nonexistent --shell /usr/sbin/nologin streept

COPY --from=builder /app/target/release/navigation-backend /app/navigation-backend
COPY --from=builder /app/migrations /app/migrations
RUN chown -R 10001:10001 /app

USER 10001:10001

EXPOSE 3001

CMD ["./navigation-backend"]
