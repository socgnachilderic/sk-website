use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::card::ProjectCard;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::pages::{NotFoundPage, UnavailablePage};
use crate::app::routes::{Detail, Page, resume_skill};
use crate::features::portfolio::{TechnologyView, fetch_technology};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// A technology and the projects that use it.
#[component]
pub(crate) fn TechnologyPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let technology = Resource::new(
        move || {
            (
                i18n.get_locale(),
                params.read().get("slug").unwrap_or_default(),
            )
        },
        |(lang, slug)| fetch_technology(lang.code().to_owned(), slug),
    );

    view! {
        <Transition>
            {move || Suspend::new(async move {
                match technology.await {
                    Ok(Some(found)) => view! { <TechnologySheet found /> }.into_any(),
                    Ok(None) => view! { <NotFoundPage /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn TechnologySheet(found: TechnologyView) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let TechnologyView { technology, case_studies, skill } = found.clone();
            let name = owner.full_name();
            let technology_name = technology.name.clone();
            let title = {
                let technology = technology_name.clone();
                Signal::derive(move || {
                    t_string!(i18n, technology.title, technology = &technology, name = &name).to_string()
                })
            };
            let heading = {
                let technology = technology_name.clone();
                move || t_string!(i18n, technology.heading, technology = &technology).to_string()
            };
            let lede = move || t_string!(i18n, technology.lede, technology = &technology_name).to_string();
            let detail = (Detail::Technology, technology.slug.clone());
            let empty = case_studies.is_empty();
            view! {
                <PageMeta title page=None detail />
                <SiteHeader owner=owner.clone() />
                <main class="projects layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, technology.kicker)}</span>
                        <h1>{heading}</h1>
                        <p>{lede}</p>
                    </header>
                    {if empty {
                        view! { <p class="projects-note">{move || t_string!(i18n, technology.empty)}</p> }.into_any()
                    } else {
                        view! {
                            <div class="project-list">
                                {case_studies.into_iter().map(|card| view! { <ProjectCard card /> }).collect_view()}
                            </div>
                        }
                            .into_any()
                    }}
                    <div class="projects-links">
                        <a class="btn" href=move || Page::Projects.path(i18n.get_locale())>
                            {move || t_string!(i18n, technology.all)}
                        </a>
                        {skill.map(|skill| view! {
                            <a class="btn btn-line" href=move || resume_skill(i18n.get_locale(), &skill)>
                                {move || t_string!(i18n, technology.skill)}
                            </a>
                        })}
                    </div>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
