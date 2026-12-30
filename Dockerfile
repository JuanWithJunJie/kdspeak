# Build the offline HTTP server. Voice files are mounted at runtime.
FROM rust:1.94.0-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples
COPY include ./include
RUN cargo build --release --locked --bin kdspeak

FROM debian:bookworm-slim
RUN useradd --system --create-home kdspeak
COPY --from=build /src/target/release/kdspeak /usr/local/bin/kdspeak
USER kdspeak
EXPOSE 59125
ENTRYPOINT ["kdspeak", "serve", "--bind", "0.0.0.0:59125"]
