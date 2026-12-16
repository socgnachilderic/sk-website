use leptos::prelude::*;

use crate::features::profile::OwnerIdentity;
use crate::shared::i18n::{fill, use_messages};

/// The first screen of the home page: who the owner is and what they do.
#[component]
pub(crate) fn Hero(owner: OwnerIdentity) -> impl IntoView {
    let t = use_messages();
    let first_name = owner.first_name;

    view! {
        <section class="hero" aria-labelledby="hero-title">
            <div class="layout-container hero-grid">
                <div class="hero-copy">
                    <h1 id="hero-title">
                        {move || fill(t.get().home.greeting, "first_name", &first_name)}
                    </h1>
                    <p class="lede">{move || t.get().home.lede}</p>
                </div>
                <HeroDrawing />
            </div>
        </section>
    }
}

/// A sheet of the drawing board: a rail, two modules and the vermilion marble
/// that stands for a request. The full journey replaces it in a later phase.
#[component]
fn HeroDrawing() -> impl IntoView {
    let t = use_messages();

    view! {
        <svg class="hero-drawing" viewBox="0 0 460 420" aria-hidden="true">
            <path class="rail" d="M40 40H330a60 60 0 0 1 60 60V330a60 60 0 0 1-60 60H120" />
            <path class="rail-done" d="M40 40H330a60 60 0 0 1 60 60V210" />
            <g class="module">
                <rect x="70" y="80" width="220" height="104" rx="14" />
                <rect x="70" y="214" width="220" height="80" rx="14" />
            </g>
            <g class="ink">
                <circle cx="92" cy="102" r="5" />
                <circle cx="108" cy="102" r="5" />
                <circle cx="124" cy="102" r="5" />
            </g>
            <rect class="accent" x="92" y="148" width="96" height="18" rx="9" />
            <g class="draft">
                <rect x="88" y="240" width="56" height="38" rx="6" />
                <rect x="152" y="240" width="56" height="38" rx="6" />
                <rect x="216" y="240" width="56" height="38" rx="6" />
            </g>
            <text class="label" x="88" y="232">
                {move || t.get().home.drawing_domain}
            </text>
            <path class="dimension" d="M70 330h220M70 323v14M290 323v14" />
            <text class="dimension-label" x="180" y="356" text-anchor="middle">
                {move || t.get().home.drawing_dimension}
            </text>
            <ellipse class="shadow" cx="390" cy="236" rx="16" ry="5" />
            <circle class="marble" cx="390" cy="210" r="17" />
            <circle class="marble-highlight" cx="384" cy="204" r="5" />
        </svg>
    }
}
