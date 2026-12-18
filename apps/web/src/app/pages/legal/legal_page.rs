use leptos::prelude::*;

use super::clause::Clause;
use crate::app::layout::{
    HEAD_LICENCE, HEAD_SOURCE, PUBLIC_EMAIL, PageMeta, SOURCE_LICENCE, SiteFooter, SiteHeader,
    WithOwner, mail_to,
};
use crate::app::routes::Page;
use crate::features::legal::fetch_hosting;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, td_string, use_i18n};

/// The legal notice: who publishes the site, who hosts it, the rights on
/// its work and what it borrows.
#[component]
pub(crate) fn LegalPage() -> impl IntoView {
    let i18n = use_i18n();
    let hosting = Resource::new(|| (), |()| fetch_hosting());
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = {
                let name = name.clone();
                Signal::derive(move || t_string!(i18n, legal.title, name = &name).to_string())
            };
            view! {
                <PageMeta title page=Some(Page::Legal) />
                <SiteHeader owner=owner.clone() />
                <main class="notice layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, legal.kicker)}</span>
                        <h1>{move || t_string!(i18n, legal.heading)}</h1>
                    </header>
                    <Clause heading=|locale| td_string!(locale, legal.publisher.heading)>
                        <p>{move || t_string!(i18n, legal.publisher.body, name = &name).to_string()}</p>
                        <p>
                            {move || t_string!(i18n, legal.contact)}
                            " "
                            <a class="pencil" href=mail_to()>{PUBLIC_EMAIL}</a>
                        </p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, legal.hosting.heading)>
                        <Transition>
                            {move || Suspend::new(async move {
                                let host = hosting.await.ok().flatten();
                                view! {
                                    <p>
                                        {move || {
                                            host.clone()
                                                .unwrap_or_else(|| t_string!(i18n, legal.hosting.pending).to_owned())
                                        }}
                                    </p>
                                }
                            })}
                        </Transition>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, legal.rights.heading)>
                        <p>{move || t_string!(i18n, legal.rights.body)}</p>
                        <p>
                            <a class="pencil" href=SOURCE_LICENCE>
                                {move || t_string!(i18n, legal.rights.licence)}
                            </a>
                        </p>
                    </Clause>
                    <Clause heading=|locale| td_string!(locale, legal.credits.heading)>
                        <p>
                            {move || t_string!(i18n, legal.credits.head)}
                            " "
                            <q>
                                <a class="pencil" href=HEAD_SOURCE>
                                    "Base Mesh – 01"
                                </a>
                            </q>
                            " "
                            {move || t_string!(i18n, legal.credits.head_author)}
                            " "
                            <a class="pencil" href=HEAD_LICENCE rel="license">
                                "CC BY 4.0"
                            </a>
                            {move || t_string!(i18n, legal.credits.head_changes)}
                        </p>
                        <p>{move || t_string!(i18n, legal.credits.fonts)}</p>
                    </Clause>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
