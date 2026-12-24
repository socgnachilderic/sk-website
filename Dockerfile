# syntax=docker/dockerfile:1

# Build: the server, the WebAssembly bundle, the stylesheet and the CLI, all
# gathered in /out. The delivery pipeline builds them itself, where its cache
# is, and gives them in place of this stage (`--build-context build=…`).
FROM rust:1-trixie AS build
RUN cargo install --locked cargo-leptos@0.3.14
WORKDIR /src
COPY . .
# The toolchain and the wasm32 target come from rust-toolchain.toml.
RUN cargo leptos build --release --precompress --split \
    && cargo build --release --locked -p sk-cli \
    && mkdir /out \
    && cp -r target/release/sk-web target/release/hash.txt target/release/sk-cli target/site /out/

# Run: a slim image holding the two binaries and the site's static files.
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app sk
WORKDIR /app
COPY --from=build /out/sk-web /out/hash.txt ./
COPY --from=build /out/sk-cli /usr/local/bin/sk-cli
COPY --from=build /out/site ./site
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
