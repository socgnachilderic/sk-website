use leptos::prelude::*;
use leptos_icons::Icon;

use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;

/// Folds the sidebar into a rail of icons, or opens it. `<html data-side>`
/// carries the choice, set before the first paint by the document head's
/// script: the stored one, else folded on a narrow screen.
#[component]
pub(crate) fn Fold() -> impl IntoView {
    let i18n = use_i18n();
    let folded = RwSignal::new(false);
    Effect::new(move |_| folded.set(is_folded()));
    let toggle = move |_| {
        let fold = !is_folded();
        browser::keep_root_data("side", if fold { "rail" } else { "full" });
        folded.set(fold);
    };

    view! {
        <button
            class="side-fold"
            type="button"
            aria-controls="workshop-nav"
            aria-expanded=move || (!folded.get()).to_string()
            aria-label=move || if folded.get() { t_string!(i18n, admin.unfold) } else { t_string!(i18n, admin.fold) }
            on:click=toggle
        >
            <Icon icon=icondata_lu::LuPanelLeft />
        </button>
    }
}

fn is_folded() -> bool {
    browser::root_data("side").as_deref() == Some("rail")
}
