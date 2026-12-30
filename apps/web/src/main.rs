//! Web server: serves the pages, the WebAssembly bundle and the server functions.

use anyhow::Context;
use leptos::prelude::*;
use sk_web::server::{
    AppState, SiteConfig, asked_to_stop, deliveries_from_env, empty_trash_on_time,
    identity_provider_from_env, listen_for_content_changes, logging, media_from_env, router,
    send_news_on_time,
};
use sqlx::PgPool;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing `.env` file is fine: variables may come from the environment.
    dotenvy::dotenv().ok();
    logging::init();

    let configuration = get_configuration(None).context("invalid Leptos configuration")?;
    let leptos_options = configuration.leptos_options;
    let address = leptos_options.site_addr;
    let site = SiteConfig::from_env()?;
    // A public site names its host in its legal notice.
    anyhow::ensure!(
        !site.is_secure() || site.hosting().is_some(),
        "HOSTING_PROVIDER must name the host (name, address, contact) when SITE_URL is https"
    );
    let deliveries = deliveries_from_env(&site)?;
    let provider = identity_provider_from_env(&site)?;
    let media = media_from_env().await?;

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let pool = PgPool::connect(&database_url)
        .await
        .context("cannot connect to the database")?;

    let state = AppState::new(pool.clone(), site, deliveries, provider, media)?;
    // `sk-cli` announces what it imports: the cache forgets it.
    tokio::spawn(listen_for_content_changes(pool, state.cache()));
    tokio::spawn(empty_trash_on_time(state.clone()));
    tokio::spawn(send_news_on_time(state.clone()));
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
    .with_graceful_shutdown(asked_to_stop())
    .await
    .context("server stopped unexpectedly")
}
