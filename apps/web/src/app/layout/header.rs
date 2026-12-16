use leptos::ev;
use leptos::prelude::*;

use super::{LanguageMenu, ThemeToggle};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::shared::components::Logo;
use crate::shared::i18n::{fill, use_lang, use_messages};

/// Distance scrolled, in pixels, past which the bar tightens.
const TIGHTEN_AFTER: f64 = 8.0;

/// The bar at the top of every page: the logo and the owner's name, then the
/// language menu and the theme switch. It tightens once the page scrolls.
#[component]
pub(crate) fn SiteHeader(owner: OwnerIdentity) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let name = owner.full_name();
    let home_label = {
        let name = name.clone();
        move || fill(t.get().header.home_link, "name", &name)
    };

    let scrolled = RwSignal::new(false);
    let is_scrolled = move || window().scroll_y().unwrap_or_default() > TIGHTEN_AFTER;
    Effect::new(move |_| scrolled.set(is_scrolled()));
    let listener = window_event_listener(ev::scroll, move |_| scrolled.set(is_scrolled()));
    on_cleanup(move || listener.remove());

    view! {
        <a class="skip-link" href="#content">
            {move || t.get().header.skip_link}
        </a>
        <header class="nav" id="top" class:scrolled=move || scrolled.get()>
            <div class="layout-container nav-row">
                <a class="logo" href=move || Page::Home.path(lang.get()) aria-label=home_label>
                    <Logo />
                    <span>{name}<small>{move || t.get().meta.job_title}</small></span>
                </a>
                <div class="tools">
                    <LanguageMenu />
                    <ThemeToggle />
                </div>
            </div>
        </header>
    }
}
