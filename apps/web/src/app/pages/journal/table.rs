use leptos::prelude::*;

use super::words;
use crate::app::pages::lists::ListAddress;
use crate::app::routes::{Detail, Page};
use crate::features::journal::{JOURNAL, JournalLineView};
use crate::features::listing::Listing;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Chip, EmptyState, FilterChips, Pagination, SearchField, Skeleton};
use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

type Lines = Resource<Result<Listing<JournalLineView>, AppError>>;

fn text(i18n: leptos_i18n::I18nContext<Locale>, of: fn(Locale) -> &'static str) -> Signal<String> {
    Signal::derive(move || of(i18n.get_locale()).to_owned())
}

/// Where a line's subject is edited, while it exists.
fn link(locale: Locale, line: &JournalLineView) -> Option<String> {
    if words::is_gone(&line.action) {
        return None;
    }

    match line.kind.as_str() {
        "article" => Some(Detail::AdminArticle.path(locale, &line.id)),
        "case_study" => Some(Detail::AdminCaseStudy.path(locale, &line.id)),
        "presentation" => Some(Detail::AdminPresentation.path(locale, &line.id)),
        "page" => Some(Detail::AdminPage.path(locale, &line.id)),
        "topic" => Some(Page::AdminTopics.path(locale)),
        "quote" | "journey_step" => Some(Page::AdminQuotes.path(locale)),
        "book" => Some(Page::AdminReading.path(locale)),
        "post" => Some(Page::AdminPosts.path(locale)),
        "catalogue_item" | "skill_group" => Some(Page::AdminCatalogue.path(locale)),
        "contact_request" => Some(Page::AdminRequests.path(locale)),
        "comment" | "commenter" => Some(Page::AdminComments.path(locale)),
        "organisation" => Some(Page::AdminClients.path(locale)),
        "project" => Some(Detail::AdminProject.path(locale, &line.id)),
        "profile" => Some(Page::AdminProfile.path(locale)),
        _ => None,
    }
}

/// The journal in a table: a filter by name and by kind above it, the
/// pages below. The toolbar stays put while the server answers.
#[component]
pub(super) fn JournalTable(lines: Lines, address: ListAddress) -> impl IntoView {
    let i18n = use_i18n();
    let counts = RwSignal::new(Vec::<(String, usize)>::new());
    Effect::new(move |_| {
        if let Some(Ok(listing)) = lines.get() {
            if address.page.get_untracked() != listing.page {
                address.page.set(listing.page);
            }

            counts.set(listing.counts.clone());
        }
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        JOURNAL
            .filters
            .iter()
            .map(|filter| Chip {
                value: *filter,
                label: words::kinds(locale, filter).to_owned(),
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
                <SearchField value=address.text label=text(i18n, |locale| td_string!(locale, journal.filter)) />
                <FilterChips chips selected=address.filter label=text(i18n, |locale| td_string!(locale, journal.kinds_label)) />
            </div>
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let Ok(listing) = lines.await else {
                        return view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, journal.unavailable)}</p>
                        }
                            .into_any();
                    };

                    let nothing = listing.count("all") == Some(0)
                        && address.query.with_untracked(|query| query.text.trim().is_empty());

                    if nothing {
                        view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, admin.sections.journal).to_owned())
                                body=Signal::derive(move || t_string!(i18n, journal.empty).to_owned())
                            />
                        }
                            .into_any()
                    } else {
                        view! { <Rows listing address /> }.into_any()
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn Rows(listing: Listing<JournalLineView>, address: ListAddress) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = crate::shared::hydration::use_hydrated();
    let Listing {
        items,
        total,
        pages,
        ..
    } = listing;
    let empty = items.is_empty();
    let rows = items
        .into_iter()
        .map(|line| {
            let at: Moment = line.at;
            let subject = {
                let line = line.clone();
                move || {
                    let locale = i18n.get_locale();
                    let name = words::subject(locale, &line);

                    match link(locale, &line) {
                        Some(href) => view! { <a class="t-title" href=href>{name}</a> }.into_any(),
                        None => view! { <span class="t-title">{name}</span> }.into_any(),
                    }
                }
            };
            let (author, kind, action) = (line.author, line.kind.clone(), line.action.clone());
            view! {
                <tr>
                    <td class="nw">
                        <time class="t-mono" datetime=at.iso()>
                            {move || {
                                let hydrated = hydrated.get();
                                let shown = at.shown(hydrated);
                                let day = shown.day.relative(Moment::now().shown(hydrated).day, i18n.get_locale());
                                format!("{day} · {}", shown.time())
                            }}
                        </time>
                    </td>
                    <td class="hide-sm">{move || words::author(i18n.get_locale(), author)}</td>
                    <td>{move || words::action(i18n.get_locale(), &action)}</td>
                    <td class="lead">
                        {subject}
                        <span class="t-sub">{move || words::kind(i18n.get_locale(), &kind)}</span>
                    </td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, journal.column_when)}</th>
                        <th scope="col" class="hide-sm">{move || t_string!(i18n, journal.column_who)}</th>
                        <th scope="col">{move || t_string!(i18n, journal.column_what)}</th>
                        <th scope="col">{move || t_string!(i18n, journal.column_subject)}</th>
                    </tr>
                </thead>
                <tbody>
                    {rows}
                    <tr class="empty-row" class:hidden=!empty>
                        <td colspan="4">{move || t_string!(i18n, journal.none_match)}</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <footer class="table-foot">
            <span>{move || t_string!(i18n, journal.total, count = total).to_string()}</span>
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
