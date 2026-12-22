//! The title block of the sheet: the logo, the drawing's reference, the
//! language and the theme.

use leptos::prelude::*;

use crate::app::layout::{LanguageMenu, ThemeToggle};
use crate::app::routes::Page;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Logo;

#[component]
pub(super) fn SheetTop() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <header class="setup-top">
            <a
                class="logo"
                href=move || Page::Home.path(i18n.get_locale())
                aria-label=move || t_string!(i18n, setup.home_link)
            >
                <Logo />
            </a>
            <span class="setup-cartouche">{move || t_string!(i18n, setup.sheet)}</span>
            <div class="setup-tools">
                <LanguageMenu id="setup-language" />
                <ThemeToggle />
            </div>
        </header>
    }
}
