use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};

/// Chart or table: the same figures, drawn or listed.
#[component]
pub(super) fn ViewToggle(table: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <div class="telling view-toggle" role="group" aria-label=move || t_string!(i18n, admin.dashboard.audience.view_label)>
            <button type="button" aria-pressed=move || (!table.get()).to_string() on:click=move |_| table.set(false)>
                {move || t_string!(i18n, admin.dashboard.audience.chart)}
            </button>
            <button type="button" aria-pressed=move || table.get().to_string() on:click=move |_| table.set(true)>
                {move || t_string!(i18n, admin.dashboard.audience.table)}
            </button>
        </div>
    }
}
