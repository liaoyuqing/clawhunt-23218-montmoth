FROM rust:1.83.0-bookworm

RUN rustup component add clippy rustfmt && \
    apt-get update && \
    apt-get install -y --no-install-recommends python3 ca-certificates && \
    rm -rf /var/lib/apt/lists/*

ENV CARGO_NET_OFFLINE=true
ENV RUST_BACKTRACE=1

WORKDIR /workspace
COPY starter /workspace/starter
WORKDIR /workspace/starter
