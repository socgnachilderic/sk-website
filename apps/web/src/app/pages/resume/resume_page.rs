use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::angles::Angles;
use super::entry_list::{EntryList, Heading};
use super::resume_head::ResumeHead;
use super::skills::Skills;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::features::resume::{ResumeView, fetch_resume};
use crate::i18n::{t_string, use_i18n};

/// The public résumé, told from the address' `angle` when items were
/// written for it.
#[component]
pub(crate) fn ResumePage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let resume = Resource::new(
        move || (i18n.get_locale(), query.read().get("angle")),
        |(lang, angle)| fetch_resume(lang.code().to_owned(), angle),
    );

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = {
                let name = name.clone();
                Signal::derive(move || t_string!(i18n, resume.title, name = &name).to_string())
            };
            view! {
                <PageMeta title page=Some(Page::Resume) />
                <SiteHeader owner=owner.clone() />
                <main class="resume layout-container" id="content" tabindex="-1">
                    <Transition>
                        {
                            let name = name.clone();
                            move || {
                                let name = name.clone();
                                Suspend::new(async move {
                                    match resume.await {
                                        Ok(found) if !found.is_empty() => view! { <ResumeSheet found name /> }.into_any(),
                                        Ok(_) => view! {
                                            <p class="resume-note">{move || t_string!(i18n, resume.empty)}</p>
                                        }.into_any(),
                                        Err(_) => view! {
                                            <p class="resume-note" role="alert">{move || t_string!(i18n, resume.unavailable)}</p>
                                        }.into_any(),
                                    }
                                })
                            }
                        }
                    </Transition>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}

/// The sheet itself: what prints.
#[component]
fn ResumeSheet(found: ResumeView, name: String) -> impl IntoView {
    let ResumeView {
        profile,
        experiences,
        education,
        certifications,
        skill_groups,
        angles,
        angle,
        phone,
    } = found;
    view! {
        <Angles angles angle />
        <article class="resume-sheet">
            <ResumeHead name profile phone />
            <EntryList heading=Heading::Experiences entries=experiences />
            <Skills groups=skill_groups />
            <EntryList heading=Heading::Education entries=education />
            <EntryList heading=Heading::Certifications entries=certifications />
        </article>
    }
}
