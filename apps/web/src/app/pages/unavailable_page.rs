use leptos::prelude::*;
use leptos_meta::{Meta, Title};

use crate::shared::components::Logo;
use crate::shared::i18n::use_messages;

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
    let t = use_messages();

    view! {
        <Title text=move || t.get().unavailable.title />
        <Meta name="robots" content="noindex" />
        <main class="unavailable" id="content">
            <div class="layout-container">
                <Logo />
                <h1>{move || t.get().unavailable.heading}</h1>
                <p>{move || t.get().unavailable.body}</p>
            </div>
        </main>
    }
}
