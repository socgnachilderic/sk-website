use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{MoonIcon, SunIcon};

/// Switches between the light and dark themes. The stylesheet shows the sun or
/// the moon from `<html data-theme>`, so the icon is right before hydration.
#[component]
pub(crate) fn ThemeToggle() -> impl IntoView {
    let i18n = use_i18n();
    let dark = RwSignal::new(false);
    // The server cannot know the visitor's theme: read it once hydrated.
    Effect::new(move |_| dark.set(browser::is_dark()));

    view! {
        <button
            class="icon-btn theme"
            type="button"
            aria-label=move || if dark.get() { t_string!(i18n, theme.to_light) } else { t_string!(i18n, theme.to_dark) }
            on:click=move |_| dark.set(browser::toggle())
        >
            <SunIcon />
            <MoonIcon />
        </button>
    }
}

/// The theme lives in the browser; these calls are never made on the server.
#[cfg(feature = "hydrate")]
mod browser {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen(module = "/src/app/layout/theme_toggle.js")]
    extern "C" {
        #[wasm_bindgen(js_name = currentTheme)]
        fn current_theme() -> String;

        #[wasm_bindgen(js_name = toggleTheme)]
        fn toggle_theme() -> String;
    }

    pub(super) fn is_dark() -> bool {
        current_theme() == "dark"
    }

    /// Switches theme; returns whether the page is now dark.
    pub(super) fn toggle() -> bool {
        toggle_theme() == "dark"
    }
}

#[cfg(not(feature = "hydrate"))]
mod browser {
    pub(super) fn is_dark() -> bool {
        unreachable!("the theme is read in the browser only")
    }

    pub(super) fn toggle() -> bool {
        unreachable!("the theme is switched in the browser only")
    }
}
