use leptos::prelude::*;

use super::steps::Steps;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::{HomeSection, Page};
use crate::features::profile::OwnerIdentity;
use crate::features::site_pages::{SiteCopy, Spot};
use crate::i18n::{t_string, use_i18n};

/// The method page: from the need to production, and back.
#[component]
pub(crate) fn MethodPage() -> impl IntoView {
    let i18n = use_i18n();
    let copy = SiteCopy::use_copy();
    let said = move |spot: Spot| move || copy.text(spot, i18n.get_locale());
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, method.title, name = &name).to_string());
            let contact = move || format!("{}#{}", Page::Home.path(i18n.get_locale()), HomeSection::Contact.anchor());
            view! {
                <PageMeta title page=Some(Page::Method) />
                <SiteHeader owner=owner.clone() />
                <main class="method layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, method.kicker)}</span>
                        <h1>{said(Spot::MethodHeading)}</h1>
                        <p>{said(Spot::MethodLede)}</p>
                    </header>
                    <Steps />
                    <section class="method-loop" aria-labelledby="method-loop">
                        <h2 id="method-loop">{said(Spot::LoopHeading)}</h2>
                        <p>{said(Spot::LoopBody)}</p>
                        <div class="projects-links">
                            <a class="btn" href=move || Page::Projects.path(i18n.get_locale())>
                                {move || t_string!(i18n, method.projects)}
                            </a>
                            <a class="btn btn-line" href=contact>
                                {move || t_string!(i18n, header.contact)}
                            </a>
                        </div>
                    </section>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
