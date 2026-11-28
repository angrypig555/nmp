FROM rust:latest as builder
WORKDIR /usr/src/nmp
COPY . .
RUN cargo install --path .

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y extra-runtime-dependencies && rm -rf /var/lib/apt/lists*
COPY --from=builder /usr/local/cargo/bin/nmp_server /usr/local/bin/nmp_server
CMD ["nmp_server"]