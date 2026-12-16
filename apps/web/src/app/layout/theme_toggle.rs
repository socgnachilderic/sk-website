use leptos::prelude::*;

use crate::shared::components::{MoonIcon, SunIcon};
use crate::shared::i18n::use_messages;

/// Switches between the light and dark themes. The stylesheet shows the sun or
/// the moon from `<html data-theme>`, so the icon is right before hydration.
#[component]
pub(crate) fn ThemeToggle() -> impl IntoView {
    let t = use_messages();
    let dark = RwSignal::new(false);
    // The server cannot know the visitor's theme: read it once hydrated.
    Effect::new(move |_| dark.set(browser::is_dark()));

    view! {
        <button
            class="icon-btn theme"
            type="button"
            aria-label=move || if dark.get() { t.get().theme.to_light } else { t.get().theme.to_dark }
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
