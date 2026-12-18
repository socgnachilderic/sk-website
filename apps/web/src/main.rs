//! Web server: serves the pages, the WebAssembly bundle and the server functions.

use anyhow::Context;
use leptos::prelude::*;
use sk_web::server::{
    AppState, SiteConfig, code_delivery_from_env, identity_provider_from_env, router,
};
use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing `.env` file is fine: variables may come from the environment.
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let configuration = get_configuration(None).context("invalid Leptos configuration")?;
    let leptos_options = configuration.leptos_options;
    let address = leptos_options.site_addr;
    let site = SiteConfig::from_env()?;
    let delivery = code_delivery_from_env(&site)?;
    let provider = identity_provider_from_env()?;

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let pool = PgPool::connect(&database_url)
        .await
        .context("cannot connect to the database")?;

    let state = AppState::new(pool, site, delivery, provider)?;
    let app = router(state, leptos_options);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    tracing::info!("listening on http://{address}");
    // The peer's address is the visitor's, unless a proxy forwards them.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .context("server stopped unexpectedly")
}
