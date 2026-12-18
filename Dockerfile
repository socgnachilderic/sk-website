# syntax=docker/dockerfile:1

# Build: the server, the WebAssembly bundle, the stylesheet and the CLI.
FROM rust:1-bookworm AS build
RUN cargo install --locked cargo-leptos@0.3.7
WORKDIR /src
COPY . .
# The toolchain and the wasm32 target come from rust-toolchain.toml.
RUN cargo leptos build --release --precompress --split \
    && cargo build --release --locked -p sk-cli

# Run: a slim image holding the two binaries and the site's static files.
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app sk
WORKDIR /app
COPY --from=build /src/target/release/sk-web /src/target/release/hash.txt ./
COPY --from=build /src/target/release/sk-cli /usr/local/bin/sk-cli
COPY --from=build /src/target/site ./site
ENV LEPTOS_OUTPUT_NAME=sk-website \
    LEPTOS_SITE_ROOT=site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:8080 \
    LEPTOS_ENV=PROD \
    LEPTOS_HASH_FILES=true \
    RUST_LOG=info
USER sk
EXPOSE 8080
CMD ["/app/sk-web"]
