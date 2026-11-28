FROM rust:latest as builder
WORKDIR /usr/src/nmp
COPY . .
RUN cargo install --path .

FROM debian:trixie-slim
RUN rm -rf /var/lib/apt/lists*
COPY --from=builder /usr/local/cargo/bin/nmp_server /usr/local/bin/nmp_server
COPY --from=builder /usr/local/cargo/bin/nmp_generate_key /usr/local/bin/nmp_generate_key
CMD ["nmp_server"]