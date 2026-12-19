use leptos::prelude::*;

use crate::i18n::{Locale, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{Date, Moment};

/// When the recruiter was invited, until when they may read, and what
/// they did with it.
#[component]
pub(super) fn InvitationHistory(
    invited: Date,
    expires: Date,
    opened: Option<Date>,
    views: usize,
    last_view: Option<Moment>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let day = move |key: fn(Locale, String) -> String, date: Date| {
        move || key(i18n.get_locale(), date.written(i18n.get_locale()))
    };
    let count = views.to_string();

    view! {
        <p class="invitation-when">
            {day(|locale, date| td_string!(locale, invitations.invited_on, date = date).to_string(), invited)}
            " · "
            {day(|locale, date| td_string!(locale, invitations.expires_on, date = date).to_string(), expires)}
            {opened.map(|opened| view! {
                " · "
                {day(|locale, date| td_string!(locale, invitations.opened_on, date = date).to_string(), opened)}
            })}
        </p>
        {last_view.map(|last| view! {
            <p class="invitation-views">
                {move || {
                    let locale = i18n.get_locale();
                    let clock = last.shown(hydrated.get());
                    td_string!(locale, invitations.views, count = &count, date = clock.day.written(locale), time = clock.time())
                        .to_string()
                }}
            </p>
        })}
    }
}
