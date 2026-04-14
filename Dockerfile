FROM rust:1.75 as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/party_relay /usr/local/bin/

ENV RELAY_PORT=3000
ENV RELAY_HOST=0.0.0.0
ENV RUST_LOG=info

EXPOSE 3000

CMD ["party_relay"]
