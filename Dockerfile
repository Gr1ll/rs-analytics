FROM rust:1.95-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/rs-analytics /usr/local/bin/rs-analytics
COPY .env .
ENV BIND_ADDR=0.0.0.0:8080
ENV RUST_LOG=info
EXPOSE 8080
CMD ["rs-analytics"]
