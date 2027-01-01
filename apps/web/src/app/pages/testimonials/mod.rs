//! What clients say of the collaboration: every testimonial on one page,
//! and each on its own, where readers comment it. Until one is published,
//! the list answers as any missing page.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::discussion::Discussion;
use super::{NotFoundPage, UnavailablePage};
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::{Detail, Page};
use crate::features::profile::OwnerIdentity;
use crate::features::testimonials::{
    TestimonialPageView, TestimonialView, fetch_testimonial, list_testimonials,
};
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// `/{lang}/testimonials`.
#[component]
pub(crate) fn TestimonialsPage() -> impl IntoView {
    let told = Resource::new(|| (), |()| list_testimonials());
    view! {
        <Transition>
            {move || Suspend::new(async move {
                match told.await {
                    Ok(told) if told.is_empty() => view! { <NotFoundPage /> }.into_any(),
                    Ok(told) => view! { <All told /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn All(told: Vec<TestimonialView>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || {
                t_string!(i18n, testimonials.title, name = &name).to_string()
            });
            let told = told.clone();
            view! {
                <PageMeta title page=Some(Page::Testimonials) />
                <SiteHeader owner=owner.clone() />
                <main class="articles layout-container" id="content" tabindex="-1">
                    <header class="articles-intro">
                        <span class="layer">{move || t_string!(i18n, testimonials.kicker)}</span>
                        <h1>{move || t_string!(i18n, testimonials.heading)}</h1>
                        <p>{move || t_string!(i18n, testimonials.lede)}</p>
                    </header>
                    <ul class="testimonial-list">
                        {told.into_iter().map(|told| view! { <TestimonialCard told /> }).collect_view()}
                    </ul>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}

/// A testimonial among others, leading to its own page.
#[component]
pub(super) fn TestimonialCard(told: TestimonialView) -> impl IntoView {
    let i18n = use_i18n();
    let id = told.id.clone();
    view! {
        <li class="testimonial">
            <Words told=told.clone() />
            <Signature told />
            <a class="pencil" href=move || Detail::Testimonial.path(i18n.get_locale(), &id)>
                {move || t_string!(i18n, testimonials.react)}
            </a>
        </li>
    }
}

#[component]
fn Words(told: TestimonialView) -> impl IntoView {
    view! {
        <blockquote class="testimonial-words" lang=told.language.code()>
            <p>{told.text}</p>
        </blockquote>
    }
}

/// Who said it, for which organisation when they let it show, and when it
/// was published.
#[component]
fn Signature(told: TestimonialView) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let at = told.published;
    view! {
        <p class="testimonial-by">
            <strong>{told.name}</strong>
            {told.organisation.map(|organisation| view! { <span>{organisation}</span> })}
            <time datetime=at.iso()>
                {move || at.shown(hydrated.get()).day.written(i18n.get_locale())}
            </time>
        </p>
    }
}

/// `/{lang}/testimonials/{id}`.
#[component]
pub(crate) fn TestimonialPage() -> impl IntoView {
    let params = use_params_map();
    let told = Resource::new(
        move || params.read().get("slug").unwrap_or_default(),
        fetch_testimonial,
    );
    view! {
        <Transition>
            {move || Suspend::new(async move {
                match told.await {
                    Ok(Some(told)) => view! { <Sheet told /> }.into_any(),
                    Ok(None) => view! { <NotFoundPage /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn Sheet(told: TestimonialPageView) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let TestimonialPageView { testimonial, discussion } = told.clone();
            let owner_name = owner.full_name();
            let author = testimonial.name.clone();
            let title = Signal::derive(move || {
                format!(
                    "{} · {owner_name}",
                    t_string!(i18n, testimonials.of, name = &author),
                )
            });
            let heading = testimonial.name.clone();
            view! {
                <PageMeta
                    title
                    page=None
                    detail=(Detail::Testimonial, testimonial.id.clone())
                />
                <SiteHeader owner=owner.clone() />
                <main class="article-page" id="content" tabindex="-1">
                    <article class="article layout-container">
                        <header class="article-head">
                            <a class="back-link" href=move || Page::Testimonials.path(i18n.get_locale())>
                                {move || t_string!(i18n, testimonials.all)}
                            </a>
                            <h1>
                                {move || t_string!(i18n, testimonials.of, name = &heading).to_string()}
                            </h1>
                        </header>
                        <div class="article-columns">
                            <aside class="article-aside">
                                <Signature told=testimonial.clone() />
                            </aside>
                            <div class="article-body">
                                <Words told=testimonial />
                            </div>
                        </div>
                    </article>
                    {discussion.map(|discussion| view! { <Discussion discussion /> })}
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
