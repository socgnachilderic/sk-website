use leptos::prelude::*;

use super::language_name;
use super::list_state::{ListState, Order, shown};
use super::presentation_row::PresentationRow;
use crate::features::presentations::PresentationLine;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Chip, FilterChips, SearchField, SortHeader};

/// The presentations in a table: a filter by title and by language above
/// it, columns to sort by, and a count below.
#[component]
pub(super) fn PresentationTable(
    lines: Vec<PresentationLine>,
    state: ListState,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let lines = StoredValue::new(lines);
    let ListState {
        query,
        language,
        order,
        hidden,
    } = state;
    let rows = Memo::new(move |_| {
        lines.with_value(|lines| {
            shown(
                lines,
                &query.get(),
                language.get(),
                order.get(),
                &hidden.get(),
            )
        })
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        let hidden = hidden.get();
        let count = |code: &str| {
            lines.with_value(|lines| {
                lines
                    .iter()
                    .filter(|line| !hidden.contains(&line.presentation.id))
                    .filter(|line| code.is_empty() || line.presentation.language == code)
                    .count()
            })
        };
        ["", "fr", "en"]
            .into_iter()
            .map(|code| Chip {
                value: code,
                label: if code.is_empty() {
                    t_string!(i18n, presentations.all_languages).to_owned()
                } else {
                    language_name(locale, code).to_owned()
                },
                count: Some(count(code)),
            })
            .collect()
    });
    let label = |text: fn(crate::i18n::Locale) -> &'static str| {
        Signal::derive(move || text(i18n.get_locale()).to_owned())
    };

    view! {
        <section class="card table-card">
            <div class="toolbar">
                <SearchField value=query label=label(|locale| crate::i18n::td_string!(locale, presentations.filter)) />
                <FilterChips chips selected=language label=label(|locale| crate::i18n::td_string!(locale, presentations.col_language)) />
            </div>
            <div class="table-wrap">
                <table class="schedule">
                    <thead>
                        <tr>
                            <SortHeader
                                label=label(|locale| crate::i18n::td_string!(locale, presentations.col_title))
                                by=Order::Title
                                default=Order::Changed
                                sort=order
                            />
                            <th scope="col" class="hide-sm">{move || t_string!(i18n, presentations.col_language)}</th>
                            <th scope="col" class="num hide-sm">{move || t_string!(i18n, presentations.col_items)}</th>
                            <th scope="col">{move || t_string!(i18n, presentations.col_invitations)}</th>
                            <SortHeader
                                label=label(|locale| crate::i18n::td_string!(locale, presentations.col_read))
                                by=Order::Read
                                default=Order::Changed
                                sort=order
                                descending=true
                                class="hide-sm"
                            />
                            <th scope="col">
                                <span class="sr-only">{move || t_string!(i18n, presentations.col_actions)}</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each=move || rows.get() key=|line| line.presentation.id.clone() let(line)>
                            <PresentationRow line hidden changed />
                        </For>
                        <tr class="empty-row" class:hidden=move || !rows.with(Vec::is_empty)>
                            <td colspan="6">{move || t_string!(i18n, presentations.none_match)}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <footer class="table-foot">
                <span>{move || t_string!(i18n, presentations.total, count = rows.with(Vec::len)).to_string()}</span>
                <span class="hide-sm">{move || t_string!(i18n, presentations.tip)}</span>
            </footer>
        </section>
    }
}
