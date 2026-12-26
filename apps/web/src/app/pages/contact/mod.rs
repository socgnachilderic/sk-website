//! Asking for a project: a prospect describes a need, and the owner answers
//! by email or opens them a space.

mod form;

use leptos::prelude::*;

use self::form::ContactForm;
use crate::app::layout::{PUBLIC_EMAIL, PageMeta, SiteFooter, SiteHeader, WithOwner, mail_to};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// `/{lang}/contact`.
#[component]
pub(crate) fn ContactPage() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, contact.title, name = &name).to_string());
            view! {
                <PageMeta
                    title
                    page=Some(Page::Contact)
                    share=Signal::derive(move || t_string!(i18n, contact.lede).to_owned())
                />
                <SiteHeader owner=owner.clone() />
                <main class="contact-page layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, contact.kicker)}</span>
                        <h1>{move || t_string!(i18n, contact.heading)}</h1>
                        <p>{move || t_string!(i18n, contact.lede)}</p>
                    </header>
                    <ContactForm />
                    <p class="contact-else">
                        {move || t_string!(i18n, contact.or_email)}
                        " "
                        <a class="pencil" href=mail_to()>{PUBLIC_EMAIL}</a>
                    </p>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
