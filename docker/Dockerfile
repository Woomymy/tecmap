FROM rust:1.98.0-slim-trixie as builder
WORKDIR /usr/src/tecmap

COPY ./crates ./crates
COPY ./Cargo.toml ./Cargo.toml
COPY ./Cargo.lock ./Cargo.lock

RUN apt-get update && apt-get install libpq-dev protobuf-compiler curl -y
RUN cargo build --release

FROM debian:trixie-slim
RUN apt update && apt install libpq-dev ca-certificates -y && apt clean

WORKDIR /usr/bin
COPY --from=builder /usr/src/tecmap/target/release/tecmap-api ./tecmap-api
COPY --from=builder /usr/src/tecmap/target/release/tecmap-db-provision ./tecmap-db-provision
COPY ./static /usr/src/tecmap-static

ENV STATIC_PATH=/usr/src/tecmap-static

CMD ["/usr/bin/tecmap-api", "/etc/tecmap.json"]
