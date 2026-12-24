use leptos::prelude::*;
use leptos_meta::{Meta, Title};

use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Logo;

/// Shown when a page cannot be built, for instance when the database is down.
/// Answers 503 so that search engines come back later.
#[component]
pub(crate) fn UnavailablePage() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        use axum::http::{HeaderValue, StatusCode, header::RETRY_AFTER};

        response.set_status(StatusCode::SERVICE_UNAVAILABLE);
        response.insert_header(RETRY_AFTER, HeaderValue::from_static("300"));
    }

    let i18n = use_i18n();

    view! {
        <Title text=move || t_string!(i18n, unavailable.title) />
        <Meta name="robots" content="noindex" />
        <main class="unavailable" id="content">
            <div class="layout-container">
                <Logo />
                <h1>{move || t_string!(i18n, unavailable.heading)}</h1>
                <p>{move || t_string!(i18n, unavailable.body)}</p>
            </div>
        </main>
    }
}
