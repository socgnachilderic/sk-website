//! Web server: serves the pages, the WebAssembly bundle and the server functions.

use anyhow::Context;
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use sk_web::app::{App, shell};
use sk_web::server::AppState;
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

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let pool = PgPool::connect(&database_url)
        .await
        .context("cannot connect to the database")?;
    let state = AppState::new(pool);

    let routes = generate_route_list(App);
    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || provide_context(state.clone()),
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    tracing::info!("listening on http://{address}");
    axum::serve(listener, app.into_make_service())
        .await
        .context("server stopped unexpectedly")
}
