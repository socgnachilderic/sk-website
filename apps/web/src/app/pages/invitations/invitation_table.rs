use leptos::prelude::*;
use leptos_icons::Icon;

use super::bulk_revoke::BulkRevoke;
use super::invitation_line::InvitationLine;
use super::table_state::TableState;
use crate::app::pages::lists::{PickPage, SelectionBar};
use crate::app::routes::Page;
use crate::features::invitations::{INVITATION_LIST, InvitationView};
use crate::features::listing::Listing;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{
    Chip, EmptyState, FilterChips, Pagination, SearchField, Skeleton, SortHeader,
};
use crate::shared::error::AppError;

/// The list the server answers with.
pub(super) type Lines = Resource<Result<Listing<InvitationView>, AppError>>;

fn shown_label(locale: Locale, shown: &str) -> &'static str {
    match shown {
        "live" => td_string!(locale, invitations.shown_live),
        "ended" => td_string!(locale, invitations.shown_ended),
        _ => td_string!(locale, invitations.shown_all),
    }
}

fn text(i18n: leptos_i18n::I18nContext<Locale>, of: fn(Locale) -> &'static str) -> Signal<String> {
    Signal::derive(move || of(i18n.get_locale()).to_owned())
}

/// The invitations in a table: a filter by name, company or address, and
/// by state, which the rows ticked replace with what can be done to them;
/// a presentation's invitations when the address names one. The toolbar
/// stays put while the server answers.
#[component]
pub(super) fn InvitationTable(
    lines: Lines,
    state: TableState,
    reload: Callback<()>,
    /// The presentation the page is narrowed to, and its title.
    narrowed: Signal<Option<(String, String)>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let TableState {
        address, selection, ..
    } = state;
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
                    .filter(|line| line.is_live())
                    .map(|line| line.id.clone())
                    .collect(),
            );
        }
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        INVITATION_LIST
            .filters
            .iter()
            .map(|value| Chip {
                value: *value,
                label: shown_label(locale, value).to_owned(),
                count: counts.with(|counts| {
                    counts
                        .iter()
                        .find(|(filter, _)| filter == value)
                        .map(|(_, count)| *count)
                }),
            })
            .collect()
    });

    view! {
        <section class="card table-card">
            <div class="toolbar">
                <SearchField value=address.text label=text(i18n, |locale| td_string!(locale, invitations.filter)) />
                <FilterChips chips selected=address.filter label=text(i18n, |locale| td_string!(locale, invitations.col_state)) />
                {move || narrowed.get().map(|(_, title)| view! {
                    <a class="narrowed" href=move || Page::AdminInvitations.path(i18n.get_locale())>
                        {move || td_string!(i18n.get_locale(), invitations.narrowed, title = &title).to_string()}
                        <span aria-hidden="true"><Icon icon=icondata_lu::LuX /></span>
                    </a>
                })}
                <SelectionBar selection>
                    <BulkRevoke selection reload />
                </SelectionBar>
            </div>
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let listing = lines.await.ok()?;
                    let nothing = listing.count("all") == Some(0)
                        && narrowed.with_untracked(Option::is_none)
                        && address.query.with_untracked(|query| query.text.trim().is_empty());
                    Some(if nothing {
                        view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, invitations.empty_title).to_owned())
                                body=Signal::derive(move || t_string!(i18n, invitations.empty).to_owned())
                            />
                        }
                            .into_any()
                    } else {
                        view! { <Rows listing state reload /> }.into_any()
                    })
                })}
            </Transition>
        </section>
    }
}

/// One page of the table and its pages.
#[component]
fn Rows(
    listing: Listing<InvitationView>,
    state: TableState,
    reload: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let TableState {
        address,
        selection,
        open,
    } = state;
    let Listing {
        items,
        total,
        pages,
        ..
    } = listing;
    let empty = items.is_empty();

    view! {
        <div class="table-wrap">
            <table class="schedule invitations-table">
                <thead>
                    <tr>
                        <PickPage selection />
                        <th scope="col" class="hide-sm"><span class="sr-only">{move || t_string!(i18n, invitations.col_detail)}</span></th>
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, invitations.col_recruiter))
                            by="recruiter"
                            default=""
                            sort=address.sort
                        />
                        <th scope="col">{move || t_string!(i18n, invitations.col_sent)}</th>
                        <th scope="col">{move || t_string!(i18n, invitations.col_state)}</th>
                        <SortHeader
                            label=text(i18n, |locale| td_string!(locale, invitations.col_access))
                            by="access"
                            default=""
                            sort=address.sort
                        />
                    </tr>
                </thead>
                {items
                    .into_iter()
                    .map(|line| view! { <InvitationLine invitation=line selection open reload /> })
                    .collect_view()}
                <tbody class:hidden=!empty>
                    <tr class="empty-row">
                        <td colspan="6">{move || t_string!(i18n, invitations.none_match)}</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <footer class="table-foot">
            <span>{move || t_string!(i18n, invitations.total, count = total).to_string()}</span>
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
