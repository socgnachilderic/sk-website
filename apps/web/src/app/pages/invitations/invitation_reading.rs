use leptos::prelude::*;

use crate::features::invitations::{SpotRead, duration};
use crate::i18n::{t_string, td_string, use_i18n};

/// What the recruiter read, part by part: the time spent on each, as a bar
/// against the longest, and the projects they opened from it.
#[component]
pub(super) fn InvitationReading(reading: Vec<SpotRead>) -> impl IntoView {
    let i18n = use_i18n();
    let total: u32 = reading.iter().map(|spot| spot.seconds).sum();

    if total == 0 {
        return view! {
            <p class="invitation-reading-none">{move || t_string!(i18n, invitations.reading_none)}</p>
        }
        .into_any();
    }

    let most = reading
        .iter()
        .map(|spot| spot.seconds)
        .max()
        .unwrap_or(1)
        .max(1);
    let longest = reading.iter().position(|spot| spot.seconds == most);

    view! {
        <details class="invitation-reading">
            <summary>
                {move || t_string!(i18n, invitations.reading_title)}
                <span>
                    {move || {
                        let locale = i18n.get_locale();
                        td_string!(locale, invitations.reading_total, time = duration(locale, total)).to_string()
                    }}
                </span>
            </summary>
            <ol>
                {reading
                    .into_iter()
                    .enumerate()
                    .map(|(index, spot)| {
                        let share = f64::from(spot.seconds) / f64::from(most);
                        let opens = spot.opens;
                        let seconds = spot.seconds;
                        let name = spot.clone();
                        view! {
                            <li class:longest={ longest == Some(index) } class:unread={ seconds == 0 }>
                                <span class="part">{move || name.name(i18n.get_locale())}</span>
                                <span class="bar" style=format!("--w: {share:.3}")></span>
                                <span class="time">
                                    {move || duration(i18n.get_locale(), seconds)}
                                    {(opens > 0).then(|| view! {
                                        <small>{move || t_string!(i18n, invitations.opened_count, count = opens)}</small>
                                    })}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </details>
    }
    .into_any()
}
