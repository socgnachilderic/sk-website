//! `/{lang}/admin/comments`: what readers write, for the owner to accept,
//! hide or remove. What waits comes first.

mod block;
mod card;
mod judging;

use leptos::prelude::*;

use self::block::BlockDialog;
use self::card::CommentCard;
use self::judging::Judging;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::lists::ListAddress;
use crate::features::discussion::{MODERATION, ModeratedView, list_comments};
use crate::features::listing::Listing;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{
    Assurance, Chip, ConfirmDialog, EmptyState, FilterChips, PageHead, Pagination, SearchField,
    Skeleton,
};
use crate::shared::error::AppError;

type Comments = Resource<Result<Listing<ModeratedView>, AppError>>;

fn filter_name(locale: Locale, filter: &str) -> &'static str {
    match filter {
        "waiting" => td_string!(locale, moderation.filters.waiting),
        "reported" => td_string!(locale, moderation.filters.reported),
        "published" => td_string!(locale, moderation.filters.published),
        "hidden" => td_string!(locale, moderation.filters.hidden),
        _ => td_string!(locale, moderation.filters.all),
    }
}

#[component]
pub(crate) fn AdminCommentsPage() -> impl IntoView {
    let i18n = use_i18n();
    let address = ListAddress::new(MODERATION);
    let comments: Comments = Resource::new(
        move || (address.query.get(), i18n.get_locale()),
        |(query, locale)| list_comments(query, locale),
    );

    view! {
        <Workshop
            section=Section::Comments
            title=|locale, name| td_string!(locale, moderation.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.comments).to_owned())
                lead=|locale| td_string!(locale, moderation.lead)
            />
            // Below `Workshop`, which holds the toasts.
            <CommentDesk comments address />
        </Workshop>
    }
}

/// The filters above, the comments, and the two dialogs their buttons open.
#[component]
fn CommentDesk(comments: Comments, address: ListAddress) -> impl IntoView {
    let i18n = use_i18n();
    let judging = Judging::new(Callback::new(move |()| comments.refetch()));
    let counts = RwSignal::new(Vec::<(String, usize)>::new());
    Effect::new(move |_| {
        if let Some(Ok(listing)) = comments.get() {
            if address.page.get_untracked() != listing.page {
                address.page.set(listing.page);
            }

            counts.set(listing.counts.clone());
        }
    });
    let chips = Signal::derive(move || {
        let locale = i18n.get_locale();
        MODERATION
            .filters
            .iter()
            .map(|filter| Chip {
                value: *filter,
                label: filter_name(locale, filter).to_owned(),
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
        <section class="card table-card moderation">
            <div class="toolbar">
                <SearchField
                    value=address.text
                    label=Signal::derive(move || t_string!(i18n, moderation.search).to_owned())
                />
                <FilterChips
                    chips
                    selected=address.filter
                    label=Signal::derive(move || t_string!(i18n, moderation.filters_label).to_owned())
                />
            </div>
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    match comments.await {
                        Ok(listing) => view! { <Cards listing address judging /> }.into_any(),
                        Err(_) => {
                            view! {
                                <p class="hint" role="alert">{move || t_string!(i18n, moderation.unavailable)}</p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
        </section>
        <BlockDialog judging />
        <ConfirmDialog
            open=judging.removing
            id="remove-comment"
            title=Signal::derive(move || t_string!(i18n, moderation.remove_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, moderation.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, moderation.remove).to_owned())
            assurance=Signal::derive(move || {
                Assurance::Typed(t_string!(i18n, moderation.remove_word).to_owned())
            })
            danger=true
            confirmed=Callback::new(move |()| judging.remove(i18n.get_locale_untracked()))
        />
    }
}

#[component]
fn Cards(listing: Listing<ModeratedView>, address: ListAddress, judging: Judging) -> impl IntoView {
    let i18n = use_i18n();

    if listing.items.is_empty() {
        // Not `.empty-state`, which hides the filters: another one may hold
        // something.
        return view! {
            <div class="moderation-empty">
                <EmptyState
                    title=Signal::derive(move || t_string!(i18n, moderation.empty).to_owned())
                    body=Signal::derive(move || t_string!(i18n, moderation.empty_body).to_owned())
                />
            </div>
        }
        .into_any();
    }

    view! {
        <ul class="moderation-list">
            {listing
                .items
                .into_iter()
                .map(|line| view! { <li><CommentCard line judging /></li> })
                .collect_view()}
        </ul>
        <footer class="table-foot">
            <Pagination
                page=address.page
                pages=listing.pages
                label=Signal::derive(move || t_string!(i18n, admin.list_pages).to_owned())
                previous=Signal::derive(move || t_string!(i18n, admin.previous_page).to_owned())
                next=Signal::derive(move || t_string!(i18n, admin.next_page).to_owned())
                named=move |n: u32| t_string!(i18n, admin.page_n, n = n).to_string()
            />
        </footer>
    }
    .into_any()
}
