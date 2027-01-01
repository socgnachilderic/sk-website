//! Server-only wiring: the dependency container, the site settings and the
//! Axum router around the Leptos application.

mod agreements;
pub(crate) mod applications;
mod auth_link;
mod caching;
mod client_files;
mod clients;
mod config;
mod delivery;
mod discussions;
mod entry_link;
pub(crate) mod figures;
mod flood_guard;
pub(crate) mod highlight;
mod identity_provider;
#[cfg(test)]
mod journey;
mod language;
pub mod logging;
mod media;
mod my_data;
mod news;
pub(crate) mod owner;
mod pdf;
mod projects;
mod protection;
mod read_cache;
mod readers;
mod seo;
pub(crate) mod session;
mod shutdown;
mod site_files;
mod social;
mod state;
mod trash;
mod workshop_wall;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::handler::Handler;
use axum::middleware;
use axum::routing::{get, post};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, file_and_error_handler_with_context, generate_route_list};
use tower_http::compression::CompressionLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};

use crate::app::{App, shell};
use crate::features::account::MY_DATA_PATH;
use crate::features::clients::FILES_PATH;
use crate::features::document::editor::upload::UPLOAD_PATH;
use caching::CachePolicy;
pub use config::{InvalidOrigin, SiteConfig};
pub use delivery::{Deliveries, InvalidDelivery, deliveries_from_env};
pub use identity_provider::{InvalidProvider, identity_provider_from_env};
pub use media::{InvalidMedia, media_from_env};
pub use news::send_news_on_time;
pub use read_cache::{ReadCache, listen as listen_for_content_changes};
pub use shutdown::asked_to_stop;
pub use state::AppState;
pub(crate) use state::CatalogueWriter;
pub use trash::empty_trash_on_time;

/// The whole site: pages, server functions, static files and the answers for
/// crawlers, with compression and cache headers; each request is named
/// (`x-request-id`, sent back too) and logged.
pub fn router(state: AppState, options: LeptosOptions) -> Router {
    let provide_state = {
        let state = state.clone();
        move || provide_context(state.clone())
    };
    let pdf_state = state.clone();
    let image_state = state.clone();
    let upload_state = state.clone();
    let deposit_state = state.clone();
    let file_state = state.clone();
    let origin = state.site().origin().to_owned();
    let secure = state.site().is_secure();
    let sitemap_state = state.clone();
    let wall_state = state.clone();
    let policy = CachePolicy {
        hashed_bundle: options.hash_files,
    };
    let page = |options: LeptosOptions| {
        protection::guard_page(&options);
        shell(options)
    };

    pdf::article_routes(&state)
        .merge(access_routes(&state))
        .route("/", get(seo::language_redirect))
        .route(
            "/robots.txt",
            get(move || async move { seo::robots(&origin) }),
        )
        .route(
            "/sitemap.xml",
            get(move || seo::sitemap(sitemap_state.clone())),
        )
        .route(
            "/presentation/{id}/pdf",
            get(move |id, headers| pdf::download(pdf_state.clone(), id, headers)),
        )
        .route(
            "/media/{kind}/{name}",
            get(move |image| media::serve(image_state.clone(), image)),
        )
        .route(
            &format!("{UPLOAD_PATH}/{{kind}}"),
            post(move |kind, file, headers, body| {
                media::upload(upload_state.clone(), kind, file, headers, body)
            })
            .layer(DefaultBodyLimit::max(media::UPLOAD_LIMIT)),
        )
        .route(
            &format!("{FILES_PATH}/{{project}}"),
            post(move |project, file, headers, body| {
                client_files::deposit(deposit_state.clone(), project, file, headers, body)
            })
            .layer(DefaultBodyLimit::max(client_files::DEPOSIT_LIMIT)),
        )
        .route(
            &format!("{FILES_PATH}/{{project}}/{{document}}/{{version}}"),
            get(move |file, headers| client_files::open(file_state.clone(), file, headers)),
        )
        .leptos_routes_with_context(
            &options,
            language::in_each_language(generate_route_list(App)),
            provide_state.clone(),
            {
                let options = options.clone();
                move || page(options.clone())
            },
        )
        .fallback_service(site_files::site_files(
            &options.site_root,
            file_and_error_handler_with_context(provide_state, page).with_state(options.clone()),
        ))
        .layer(middleware::from_fn_with_state(
            policy,
            caching::cache_control,
        ))
        .layer(middleware::from_fn_with_state(
            wall_state,
            workshop_wall::hide,
        ))
        .layer(middleware::from_fn_with_state(secure, protection::protect))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(logging::log_request))
        .layer(PropagateRequestIdLayer::new(logging::REQUEST_ID))
        .layer(SetRequestIdLayer::new(logging::REQUEST_ID, MakeRequestUuid))
        .with_state(options)
}

/// The ways in that are not pages (links received by email, accounts
/// elsewhere), and what someone takes away with them.
fn access_routes(state: &AppState) -> Router<LeptosOptions> {
    let link_state = state.clone();
    let entry_state = state.clone();
    let leaving_state = state.clone();
    let back_state = state.clone();
    let my_data_state = state.clone();
    Router::new()
        .route(
            "/auth/passkey/{secret}",
            get(move |secret, headers| auth_link::open(link_state.clone(), secret, headers)),
        )
        .route(
            "/auth/link/{secret}",
            get(move |secret, headers| entry_link::open(entry_state.clone(), secret, headers)),
        )
        .route(
            "/auth/with/{provider}",
            get(move |provider| social::leave(leaving_state.clone(), provider)),
        )
        .route(
            identity_provider::CALLBACK_PATH,
            get(move |answer, headers| social::come_back(back_state.clone(), answer, headers)),
        )
        .route(
            MY_DATA_PATH,
            get(move |headers| my_data::download(my_data_state.clone(), headers)),
        )
}
