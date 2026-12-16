use leptos::prelude::*;

use crate::app::layout::{PageMeta, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::shared::components::{ArrowIcon, Logo};
use crate::shared::i18n::{fill, use_lang, use_messages};

/// The drawn error page: a broken rail and the marble that fell off it.
#[component]
pub(crate) fn NotFoundPage() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }
    let t = use_messages();
    let lang = use_lang();
    let home = move || Page::Home.path(lang.get());

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = {
                let name = name.clone();
                Signal::derive(move || fill(t.get().not_found.title, "name", &name))
            };
            view! {
                <PageMeta title page=None />
                <header class="sheet-top layout-container">
                    <a
                        class="logo"
                        href=home
                        aria-label=move || fill(t.get().header.home_link, "name", &name)
                    >
                        <Logo />
                    </a>
                    <span>{move || t.get().not_found.sheet}</span>
                </header>
                <main class="lost" id="content" tabindex="-1">
                    <div class="layout-container lost-grid">
                        <div>
                            <span class="layer">{move || t.get().not_found.label}</span>
                            <h1>{move || t.get().not_found.heading}</h1>
                            <p>{move || t.get().not_found.body}</p>
                            <a class="btn" href=home>
                                {move || t.get().not_found.back_home}
                                <ArrowIcon />
                            </a>
                        </div>
                        <LostRequestDrawing />
                    </div>
                </main>
            }
        } />
    }
}

/// The outlined « 404 » drawn in pencil, a dimension line, the broken rail and
/// the marble falling past its end.
#[component]
fn LostRequestDrawing() -> impl IntoView {
    let t = use_messages();

    view! {
        <svg class="lost-drawing" viewBox="0 0 600 420" aria-hidden="true">
            <g transform="translate(40 40)">
                // The fill comes over the pencil line once traced: it hides the
                // contours that overlap inside the glyphs.
                <text class="digits" x="0" y="190">"404"</text>
                <text class="digits-fill" x="0" y="190">"404"</text>
            </g>
            <path class="dimension" d="M40 250h388M40 243v14M428 243v14M40 250l9-4v8ZM428 250l-9-4v8Z" />
            <text class="dimension-label" x="234" y="272" text-anchor="middle">
                {move || t.get().not_found.dimension}
            </text>
            <path class="rail" d="M30 340H300" />
            <path class="rail-done" d="M30 340H300" />
            <path class="rail-break" d="M300 330l10 6-8 4 10 6" />
            <path class="dimension dashed" d="M312 300h90" />
            <text class="note" x="316" y="292">
                {move || t.get().not_found.broken_rail}
            </text>
            <ellipse class="shadow falling-shadow" cx="420" cy="396" rx="13" ry="4" />
            <g class="falling">
                <circle class="marble" cx="420" cy="382" r="13" />
                <circle class="marble-highlight" cx="416" cy="378" r="3.8" />
            </g>
            <text class="note" x="446" y="386">
                {move || t.get().not_found.marble}
            </text>
        </svg>
    }
}
