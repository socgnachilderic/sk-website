use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

/// The day the trash deletes a row for good, in the reader's calendar.
#[component]
pub(crate) fn DeletedOn(deleted: Moment) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    view! {
        <time class="t-mono" datetime=deleted.iso()>
            {move || {
                let day = deleted.shown(hydrated.get()).day.written(i18n.get_locale());
                t_string!(i18n, shelf.deleted_on, day = day).to_string()
            }}
        </time>
    }
}
