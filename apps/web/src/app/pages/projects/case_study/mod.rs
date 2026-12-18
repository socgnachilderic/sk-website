//! A case study: the overview that fits the first screen, then the story
//! for the reader who wants it.

mod blocks;
mod overview;
mod story;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::pages::{NotFoundPage, UnavailablePage};
use crate::app::routes::Detail;
use crate::features::portfolio::{CaseStudyView, fetch_case_study};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};
use overview::Overview;
use story::Story;

#[component]
pub(crate) fn CaseStudyPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let case_study = Resource::new(
        move || {
            (
                i18n.get_locale(),
                params.read().get("slug").unwrap_or_default(),
            )
        },
        |(lang, slug)| fetch_case_study(lang.code().to_owned(), slug),
    );

    view! {
        <Transition>
            {move || Suspend::new(async move {
                match case_study.await {
                    Ok(Some(case_study)) => view! { <CaseStudySheet case_study /> }.into_any(),
                    Ok(None) => view! { <NotFoundPage /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn CaseStudySheet(case_study: CaseStudyView) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let CaseStudyView { card, technologies, blocks } = case_study.clone();
            let name = owner.full_name();
            let project = card.title.clone();
            let title = Signal::derive(move || {
                t_string!(i18n, case_study.title, project = &project, name = &name).to_string()
            });
            let share = Signal::stored(card.tagline.clone());
            let detail = (Detail::CaseStudy, card.slug.clone());
            view! {
                <PageMeta title page=None detail share />
                <SiteHeader owner=owner.clone() />
                <main class="case-study" id="content" tabindex="-1">
                    <Overview card />
                    <Story blocks technologies />
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
