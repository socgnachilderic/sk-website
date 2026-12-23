use leptos::prelude::*;

use super::bulk_trash::BulkTrash;
use super::list_state::ListState;
use super::presentation_row::PresentationRow;
use crate::app::pages::lists::{PickPage, SelectionBar};
use crate::app::pages::shelf::{EmptyTrashButton, ShelfConfirm, ShelfKind, Shelving};
use crate::features::listing::Listing;
use crate::features::presentations::{
    PRESENTATION_LIST, PresentationLine, empty_presentation_trash, shelve_presentation,
};
use crate::features::shelf::{ARCHIVED, TRASH};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{
    Chip, EmptyState, FilterChips, Pagination, SearchField, Skeleton, SortHeader,
};
use crate::shared::error::AppError;

/// The list the server answers with.
pub(super) type Lines = Resource<Result<Listing<PresentationLine>, AppError>>;

fn text(i18n: leptos_i18n::I18nContext<Locale>, of: fn(Locale) -> &'static str) -> Signal<String> {
    Signal::derive(move || of(i18n.get_locale()).to_owned())
}

/// The presentations in a table: a filter by title and by language above
/// it, which the rows ticked replace with what can be done to them;
/// columns to sort by, and a count and the pages below. The toolbar stays
/// put while the server answers, so typing never loses the field.
#[component]
pub(super) fn PresentationTable(
    lines: Lines,
    state: ListState,
    /// Called once the list has changed.
    changed: Callback<()>,
    /// Opens the form that starts a presentation.
    creating: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let ListState {
        address,
        selection,
        hidden,
    } = state;
    let shelving = Shelving::new(
        ShelfKind::Presentation,
        shelve_presentation,
        hidden,
        changed,
    );
    // Fed once the page is live, so the server's page and hydration agree.
    let counts = RwSignal::new(Vec::<(String, usize)>::new());
    Effect::new(move |_| {
        if let Some(Ok(listing)) = lines.get() {
            // A page past the end was given the last one: say so.
            if address.page.get_untracked() != listing.page {
                address.page.set(listing.page);
            }

            counts.set(listing.counts.clone());
            selection.show(
                listing
                    .items
                    .iter()
                    .map(|line| line.presentation.id.clone())
                    .collect(),
            );
        }
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        PRESENTATION_LIST
            .filters
            .iter()
            .map(|code| Chip {
                value: *code,
                label: match *code {
                    "all" => td_string!(locale, presentations.all_languages).to_owned(),
                    ARCHIVED => td_string!(locale, presentations.archived).to_owned(),
                    TRASH => td_string!(locale, presentations.trash).to_owned(),
                    code => code
                        .parse::<Locale>()
                        .map_or(code, |lang| lang.named_in(locale))
                        .to_owned(),
                },
                count: counts.with(|counts| {
                    counts
                        .iter()
                        .find(|(value, _)| value == code)
                        .map(|(_, count)| *count)
                }),
            })
            .collect()
    });

    view! {
        <section class="card table-card">
            <div class="toolbar">
                <SearchField value=address.text label=text(i18n, |locale| td_string!(locale, presentations.filter)) />
                <FilterChips chips selected=address.filter label=text(i18n, |locale| td_string!(locale, presentations.col_language)) />
                <SelectionBar selection>
                    <BulkTrash state changed />
                </SelectionBar>
            </div>
            // The trash says how long it keeps things, and empties at once.
            <Show when=move || address.filter.with(|filter| *filter == TRASH)>
                <div class="toolbar trash-bar">
                    <p class="hint">{move || t_string!(i18n, shelf.trash_note)}</p>
                    {move || {
                        let count = counts
                            .with(|counts| counts.iter().find(|(value, _)| value == TRASH).map_or(0, |(_, count)| *count));
                        view! { <EmptyTrashButton kind=ShelfKind::Presentation count empty=empty_presentation_trash changed /> }
                    }}
                </div>
            </Show>
            <ShelfConfirm shelving />
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let listing = lines.await.ok()?;
                    let nothing = listing.count("all") == Some(0)
                        && address.query.with_untracked(|query| query.text.trim().is_empty());
                    Some(if nothing {
                        view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, presentations.empty_title).to_owned())
                                body=Signal::derive(move || t_string!(i18n, presentations.empty).to_owned())
                            >
                                <button class="btn btn-line" type="button" on:click=move |_| creating.set(true)>
                                    {move || t_string!(i18n, presentations.new_heading)}
                                </button>
                            </EmptyState>
                        }
                            .into_any()
                    } else {
                        view! { <Rows listing state shelving changed /> }.into_any()
                    })
                })}
            </Transition>
        </section>
    }
}

/// One page of the table, its count and its pages.
#[component]
fn Rows(
    listing: Listing<PresentationLine>,
    state: ListState,
    shelving: Shelving,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let ListState {
        address,
        selection,
        hidden,
    } = state;
    let Listing {
        items,
        total,
        pages,
        ..
    } = listing;
    let items = StoredValue::new(items);
    let rows = Memo::new(move |_| {
        let hidden = hidden.get();
        items.with_value(|items| {
            items
                .iter()
                .filter(|line| !hidden.contains(&line.presentation.id))
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <PickPage selection />
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, presentations.col_title))
                            by="title"
                            default=""
                            sort=address.sort
                        />
                        <th scope="col" class="hide-sm">{move || t_string!(i18n, presentations.col_language)}</th>
                        <th scope="col" class="num hide-sm">{move || t_string!(i18n, presentations.col_items)}</th>
                        <th scope="col">{move || t_string!(i18n, presentations.col_invitations)}</th>
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, presentations.col_read))
                            by="-read"
                            default=""
                            sort=address.sort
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
                        <PresentationRow line selection shelving changed />
                    </For>
                    <tr class="empty-row" class:hidden=move || !rows.with(Vec::is_empty)>
                        <td colspan="7">{move || t_string!(i18n, presentations.none_match)}</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <footer class="table-foot">
            <span>{move || t_string!(i18n, presentations.total, count = total).to_string()}</span>
            <span class="hide-sm tip">{move || t_string!(i18n, presentations.tip)}</span>
            <Pagination
                page=address.page
                pages=pages
                label=text(i18n, |locale| td_string!(locale, admin.list_pages))
                previous=text(i18n, |locale| td_string!(locale, admin.previous_page))
                next=text(i18n, |locale| td_string!(locale, admin.next_page))
                named=move |n: u32| t_string!(i18n, admin.page_n, n = n).to_string()
            />
        </footer>
    }
}
