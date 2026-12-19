use leptos::prelude::*;
use leptos_icons::Icon;

use super::invitation_line::InvitationLine;
use super::table_state::{Shown, TableState};
use crate::app::routes::Page;
use crate::features::invitations::InvitationView;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Chip, FilterChips, SearchField};

fn shown_label(locale: Locale, shown: Shown) -> &'static str {
    match shown {
        Shown::Live => td_string!(locale, invitations.shown_live),
        Shown::Ended => td_string!(locale, invitations.shown_ended),
        Shown::All => td_string!(locale, invitations.shown_all),
    }
}

/// The invitations in a table: a filter by name, company or address, and
/// by state; a presentation's invitations when the address names one.
#[component]
pub(super) fn InvitationTable(
    lines: Vec<InvitationView>,
    state: TableState,
    reload: Callback<()>,
    /// The presentation the page is narrowed to.
    presentation: Memo<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let narrowed_to = presentation
        .get_untracked()
        .and(lines.first().map(|line| line.label.clone()));
    let lines = StoredValue::new(lines);
    let TableState { query, shown, open } = state;
    let rows = Memo::new(move |_| {
        lines.with_value(|lines| {
            lines
                .iter()
                .filter(|line| shown.get().keeps(line) && line.matches(&query.get()))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        Shown::ALL
            .into_iter()
            .map(|value| Chip {
                value,
                label: shown_label(locale, value).to_owned(),
                count: Some(
                    lines.with_value(|lines| lines.iter().filter(|line| value.keeps(line)).count()),
                ),
            })
            .collect()
    });

    view! {
        <section class="card table-card">
            <div class="toolbar">
                <SearchField value=query label=Signal::derive(move || t_string!(i18n, invitations.filter).to_owned()) />
                <FilterChips chips selected=shown label=Signal::derive(move || t_string!(i18n, invitations.col_state).to_owned()) />
                {narrowed_to.map(|title| view! {
                    <a class="narrowed" href=move || Page::AdminInvitations.path(i18n.get_locale())>
                        {move || td_string!(i18n.get_locale(), invitations.narrowed, title = &title).to_string()}
                        <span aria-hidden="true"><Icon icon=icondata_lu::LuX /></span>
                    </a>
                })}
            </div>
            <div class="table-wrap">
                <table class="schedule invitations-table">
                    <thead>
                        <tr>
                            <th scope="col" class="hide-sm"><span class="sr-only">{move || t_string!(i18n, invitations.col_detail)}</span></th>
                            <th scope="col">{move || t_string!(i18n, invitations.col_recruiter)}</th>
                            <th scope="col">{move || t_string!(i18n, invitations.col_sent)}</th>
                            <th scope="col">{move || t_string!(i18n, invitations.col_state)}</th>
                            <th scope="col">{move || t_string!(i18n, invitations.col_access)}</th>
                        </tr>
                    </thead>
                    <For each=move || rows.get() key=|line| (line.id.clone(), line.state.clone(), line.expires.iso()) let(line)>
                        <InvitationLine invitation=line open reload />
                    </For>
                    <tbody class:hidden=move || !rows.with(Vec::is_empty)>
                        <tr class="empty-row">
                            <td colspan="5">{move || t_string!(i18n, invitations.none_match)}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    }
}
