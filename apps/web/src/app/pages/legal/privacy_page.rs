use leptos::prelude::*;

use super::clause::Clause;
use crate::app::layout::{PUBLIC_EMAIL, PageMeta, SiteFooter, SiteHeader, WithOwner, mail_to};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, td_string, use_i18n};

/// What the site keeps about its visitors, where, and for how long: it
/// follows no one.
#[component]
pub(crate) fn PrivacyPage() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, privacy.title, name = &name).to_string());
            view! {
                <PageMeta title page=Some(Page::Privacy) />
                <SiteHeader owner=owner.clone() />
                <main class="notice layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, privacy.kicker)}</span>
                        <h1>{move || t_string!(i18n, privacy.heading)}</h1>
                        <p>{move || t_string!(i18n, privacy.lede)}</p>
                    </header>
                    <Clause heading=|locale| td_string!(locale, privacy.browser.heading)>
                        <p>{move || t_string!(i18n, privacy.browser.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.audience.heading)>
                        <p>{move || t_string!(i18n, privacy.audience.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.accounts.heading)>
                        <p>{move || t_string!(i18n, privacy.accounts.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.invitations.heading)>
                        <p>{move || t_string!(i18n, privacy.invitations.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.clients.heading)>
                        <p>{move || t_string!(i18n, privacy.clients.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.feedback.heading)>
                        <p>{move || t_string!(i18n, privacy.feedback.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.comments.heading)>
                        <p>{move || t_string!(i18n, privacy.comments.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.security.heading)>
                        <p>{move || t_string!(i18n, privacy.security.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.journal.heading)>
                        <p>{move || t_string!(i18n, privacy.journal.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.mail.heading)>
                        <p>{move || t_string!(i18n, privacy.mail.body)}</p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, privacy.rights.heading)>
                        <p>
                            {move || t_string!(i18n, privacy.rights.body)}
                            " "
                            <a class="pencil" href=mail_to()>{PUBLIC_EMAIL}</a>
                        </p>
                    </Clause>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
