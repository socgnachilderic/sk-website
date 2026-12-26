//! The pages the owner tells as documents: about, services. Until one is
//! published, its address answers as any missing page.

use leptos::prelude::*;

use super::{NotFoundPage, UnavailablePage};
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::{HomeSection, Page};
use crate::features::document::DocumentBlocks;
use crate::features::profile::OwnerIdentity;
use crate::features::site_pages::{PageView, WrittenPage, fetch_page};
use crate::i18n::{t_string, use_i18n};

/// `/{lang}/about`.
#[component]
pub(crate) fn AboutPage() -> impl IntoView {
    view! { <Written page=WrittenPage::About /> }
}

/// `/{lang}/services`.
#[component]
pub(crate) fn ServicesPage() -> impl IntoView {
    view! { <Written page=WrittenPage::Services /> }
}

#[component]
fn Written(page: WrittenPage) -> impl IntoView {
    let i18n = use_i18n();
    let told = Resource::new(
        move || i18n.get_locale(),
        move |lang| fetch_page(page, lang),
    );
    view! {
        <Transition>
            {move || Suspend::new(async move {
                match told.await {
                    Ok(Some(told)) => view! { <Sheet page told /> }.into_any(),
                    Ok(None) => view! { <NotFoundPage /> }.into_any(),
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn Sheet(page: WrittenPage, told: PageView) -> impl IntoView {
    let i18n = use_i18n();
    let contact = move || {
        format!(
            "{}#{}",
            Page::Home.path(i18n.get_locale()),
            HomeSection::Contact.anchor()
        )
    };
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let PageView { title, lede, blocks } = told.clone();
            let name = owner.full_name();
            let share = lede
                .clone()
                .unwrap_or_else(|| t_string!(i18n, meta.share_description).to_owned());
            view! {
                <PageMeta
                    title=Signal::stored(format!("{title} · {name}"))
                    page=Some(page.page())
                    share=Signal::stored(share)
                />
                <SiteHeader owner=owner.clone() />
                <main class="article-page" id="content" tabindex="-1">
                    <article class="article layout-container">
                        <header class="article-head">
                            <h1>{title}</h1>
                            {lede.map(|lede| view! { <p class="article-lede">{lede}</p> })}
                        </header>
                        <div class="article-body prose">
                            <DocumentBlocks blocks />
                        </div>
                        <div class="written-end">
                            <a class="btn" href=contact>{move || t_string!(i18n, header.contact)}</a>
                        </div>
                    </article>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
