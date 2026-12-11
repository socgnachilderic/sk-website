# sk-website

Site personnel de SOCGNA Childéric, entièrement en Rust : Leptos, Axum,
PostgreSQL. L'architecture est décrite dans [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Prérequis

- Rust stable avec la cible WebAssembly (installée par `rust-toolchain.toml`)
- [`cargo-leptos`](https://github.com/leptos-rs/cargo-leptos) : `cargo install cargo-leptos --locked`
- Docker, pour PostgreSQL

Tailwind CSS est téléchargé et exécuté par `cargo-leptos` : Node n'est pas nécessaire.

## Démarrer

```bash
cp .env.example .env
cp sk-config-example.yaml sk-config.yaml
docker compose up -d
cargo run -p sk-cli -- migrate
cargo run -p sk-cli -- seed
cargo leptos watch
```

Le site est servi sur <http://127.0.0.1:3100>.

## Vérifier

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo clippy -p sk-web --all-targets --features ssr
cargo test --workspace
cargo test -p identity_infrastructure -- --ignored   # nécessite PostgreSQL et DATABASE_URL
```
