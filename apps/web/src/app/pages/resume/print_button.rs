use leptos::prelude::*;
use leptos_icons::Icon;

use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// Opens the browser's print dialog, which also saves to PDF. Disabled
/// until hydration: without its handler it would do nothing.
#[component]
pub(super) fn PrintButton() -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let print = move |_| {
        #[cfg(feature = "hydrate")]
        if let Err(error) = window().print() {
            leptos::logging::warn!("cannot print: {error:?}");
        }
    };
    view! {
        <button class="btn btn-line btn-sm" type="button" on:click=print disabled=move || !hydrated.get()>
            <span aria-hidden="true"><Icon icon=icondata_lu::LuPrinter /></span>
            {move || t_string!(i18n, resume.print)}
        </button>
    }
}
