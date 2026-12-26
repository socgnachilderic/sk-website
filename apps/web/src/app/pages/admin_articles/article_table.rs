use leptos::prelude::*;

use super::article_row::ArticleRow;
use crate::app::pages::lists::ListAddress;
use crate::app::pages::shelf::{EmptyTrashButton, ShelfConfirm, ShelfKind, Shelving};
use crate::features::blog::{
    ARTICLE_LIST, ArticleLineView, Form, empty_article_trash, shelve_article,
};
use crate::features::listing::Listing;
use crate::features::shelf::{ARCHIVED, TRASH};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{
    Chip, EmptyState, FilterChips, Pagination, SearchField, Skeleton, SortHeader,
};
use crate::shared::error::AppError;

/// The list the server answers with.
pub(super) type Lines = Resource<Result<Listing<ArticleLineView>, AppError>>;

fn text(i18n: leptos_i18n::I18nContext<Locale>, of: fn(Locale) -> &'static str) -> Signal<String> {
    Signal::derive(move || of(i18n.get_locale()).to_owned())
}

fn filter_label(locale: Locale, filter: &str) -> &'static str {
    match filter {
        "published" => td_string!(locale, filing.published),
        "drafts" => td_string!(locale, filing.drafts),
        "featured" => td_string!(locale, filing.featured),
        ARCHIVED => td_string!(locale, filing.archived),
        TRASH => td_string!(locale, filing.trash),
        _ => td_string!(locale, filing.all),
    }
}

/// The articles in a table: a filter by title and by standing above it,
/// columns to sort by, a count and the pages below. The toolbar stays put
/// while the server answers, so typing never loses the field.
#[component]
pub(super) fn ArticleTable(
    form: Form,
    lines: Lines,
    address: ListAddress,
    /// Called once the list has changed.
    changed: Callback<()>,
    /// Opens the form that starts an article.
    creating: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let shelving = Shelving::new(
        ShelfKind::Article,
        shelve_article,
        RwSignal::new(Vec::new()),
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
        }
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        ARTICLE_LIST
            .filters
            .iter()
            .map(|filter| Chip {
                value: *filter,
                label: filter_label(locale, filter).to_owned(),
                count: counts.with(|counts| {
                    counts
                        .iter()
                        .find(|(value, _)| value == filter)
                        .map(|(_, count)| *count)
                }),
            })
            .collect()
    });

    view! {
        <section class="card table-card">
            <div class="toolbar">
                <SearchField value=address.text label=text(i18n, |locale| td_string!(locale, filing.filter)) />
                <FilterChips chips selected=address.filter label=text(i18n, |locale| td_string!(locale, filing.standing)) />
            </div>
            // The trash says how long it keeps things, and empties at once.
            <Show when=move || address.filter.with(|filter| *filter == TRASH)>
                <div class="toolbar trash-bar">
                    <p class="hint">{move || t_string!(i18n, shelf.trash_note)}</p>
                    {move || {
                        let count = counts
                            .with(|counts| counts.iter().find(|(value, _)| value == TRASH).map_or(0, |(_, count)| *count));
                        view! { <EmptyTrashButton kind=ShelfKind::Article count empty=move || empty_article_trash(form) changed /> }
                    }}
                </div>
            </Show>
            <ShelfConfirm shelving />
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let Ok(listing) = lines.await else {
                        return view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, writing.unavailable)}</p>
                        }
                            .into_any();
                    };

                    let nothing = listing.count("all") == Some(0)
                        && address.query.with_untracked(|query| query.text.trim().is_empty());

                    if nothing {
                        view! {
                            <EmptyState
                                title=Signal::derive(move || form.many(i18n.get_locale()).to_owned())
                                body=Signal::derive(move || form.none_written(i18n.get_locale()).to_owned())
                            >
                                <button class="btn btn-line" type="button" on:click=move |_| creating.set(true)>
                                    {move || form.start(i18n.get_locale())}
                                </button>
                            </EmptyState>
                        }
                            .into_any()
                    } else {
                        view! { <Rows form listing address shelving changed /> }.into_any()
                    }
                })}
            </Transition>
        </section>
    }
}

/// One page of the table, its count and its pages.
#[component]
fn Rows(
    form: Form,
    listing: Listing<ArticleLineView>,
    address: ListAddress,
    shelving: Shelving,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hidden = shelving.hidden;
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
                .filter(|line| !hidden.contains(&line.id))
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, writing.column_title))
                            by="title"
                            default=""
                            sort=address.sort
                        />
                        <th scope="col">{move || t_string!(i18n, writing.column_languages)}</th>
                        <th scope="col" class="nw">{move || t_string!(i18n, filing.featured)}</th>
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, writing.column_written))
                            by="-written"
                            default=""
                            sort=address.sort
                            descending=true
                            class="hide-sm"
                        />
                        <th scope="col">
                            <span class="sr-only">{move || t_string!(i18n, filing.actions)}</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <For each=move || rows.get() key=|line| line.id.clone() let(line)>
                        <ArticleRow line shelving changed />
                    </For>
                    <tr class="empty-row" class:hidden=move || !rows.with(Vec::is_empty)>
                        <td colspan="5">{move || form.none_match(i18n.get_locale())}</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <footer class="table-foot">
            <span>{move || form.counted(i18n.get_locale(), total)}</span>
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
