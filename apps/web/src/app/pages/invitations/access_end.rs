use leptos::prelude::*;

use crate::shared::components::{DatePicker, today};
use crate::shared::i18n::Date;

/// How long an access lasts unless the owner says otherwise.
const DEFAULT_DAYS: i64 = 60;
/// The longest access the site gives.
const LONGEST_DAYS: i64 = 366;

/// The last day of an access: sixty days from today until the owner picks
/// another, at most a year away.
#[component]
pub(super) fn AccessEnd(
    #[prop(into)] id: String,
    value: RwSignal<Option<Date>>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    // Today is the browser's: known once hydrated.
    Effect::new(move || {
        if value.get_untracked().is_none()
            && let Some(today) = today()
        {
            value.set(Some(Date::from_epoch_days(
                today.epoch_days() + DEFAULT_DAYS,
            )));
        }
    });
    let latest = Signal::derive(|| {
        today().map(|today| Date::from_epoch_days(today.epoch_days() + LONGEST_DAYS))
    });
    view! { <DatePicker id value latest disabled /> }
}
