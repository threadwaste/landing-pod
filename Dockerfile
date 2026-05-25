# build
FROM rust:1-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets

RUN cargo build --release --locked

# runtime
FROM ghcr.io/linuxserver/baseimage-alpine:3.20

LABEL org.opencontainers.image.source="https://github.com/threadwaste/landing-pod"
LABEL org.opencontainers.image.description="A tiny web server for nb notebook bookmarks"
LABEL org.opencontainers.image.licenses="MIT"

# NB_DIR points the binary at the mount; NOTEBOOK and PORT are user-tunable.
ENV NB_DIR=/nb \
    NOTEBOOK=bookmarks \
    PORT=3000

COPY --from=builder /build/target/release/landing-pod /usr/local/bin/landing-pod
COPY root/ /

EXPOSE 3000
VOLUME ["/nb"]
