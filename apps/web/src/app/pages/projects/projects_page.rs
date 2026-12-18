use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::card::ProjectCard;
use super::filters::{Filter, Filters};
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::Page;
use crate::features::portfolio::{CaseStudiesView, fetch_case_studies};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// The list of projects, filtered by the address' `technology` and `kind`.
#[component]
pub(crate) fn ProjectsPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let filter = Memo::new(move |_| {
        let query = query.read();
        Filter {
            technology: query.get("technology"),
            kind: query.get("kind"),
        }
    });
    let list = Resource::new(
        move || (i18n.get_locale(), filter.get()),
        |(lang, filter)| fetch_case_studies(lang.code().to_owned(), filter.technology, filter.kind),
    );

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, projects.title, name = &name).to_string());
            view! {
                <PageMeta title page=Some(Page::Projects) />
                <SiteHeader owner=owner.clone() />
                <main class="projects layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, projects.kicker)}</span>
                        <h1>{move || t_string!(i18n, projects.heading)}</h1>
                        <p>{move || t_string!(i18n, projects.lede)}</p>
                    </header>
                    <Transition>
                        {move || Suspend::new(async move {
                            match list.await {
                                Ok(found) => view! { <ProjectList found filter=filter.get_untracked() /> }.into_any(),
                                Err(_) => view! {
                                    <p class="projects-note" role="alert">{move || t_string!(i18n, projects.unavailable)}</p>
                                }.into_any(),
                            }
                        })}
                    </Transition>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}

/// The filters, then the projects, or why there are none.
#[component]
fn ProjectList(found: CaseStudiesView, filter: Filter) -> impl IntoView {
    let i18n = use_i18n();
    let CaseStudiesView {
        case_studies,
        technologies,
        kinds,
    } = found;
    let count = case_studies.len();
    let filtered = !filter.is_empty();
    let has_projects = !technologies.is_empty() || filtered;

    view! {
        {has_projects.then(|| view! { <Filters filter technologies kinds /> })}
        <p class="projects-count" aria-live="polite">
            {move || t_string!(i18n, projects.shown, count = count)}
        </p>
        {if count > 0 {
            view! {
                <div class="project-list">
                    {case_studies.into_iter().map(|card| view! { <ProjectCard card /> }).collect_view()}
                </div>
            }
                .into_any()
        } else if filtered {
            view! { <NoMatch /> }.into_any()
        } else {
            view! { <p class="projects-note">{move || t_string!(i18n, projects.none_yet)}</p> }.into_any()
        }}
    }
}

/// The filter keeps nothing: say so, and offer the way back.
#[component]
fn NoMatch() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="projects-empty">
            <h2>{move || t_string!(i18n, projects.empty_heading)}</h2>
            <p>{move || t_string!(i18n, projects.empty_body)}</p>
            <a class="btn btn-line" href=move || Page::Projects.path(i18n.get_locale())>
                {move || t_string!(i18n, projects.clear)}
            </a>
        </div>
    }
}
