use leptos::prelude::*;

use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::{Hero, OwnerIdentity};
use crate::shared::i18n::{fill, use_messages};

#[component]
pub(crate) fn HomePage() -> impl IntoView {
    let t = use_messages();

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || fill(t.get().meta.home_title, "name", &name));
            view! {
                <PageMeta title page=Some(Page::Home) />
                <SiteHeader owner=owner.clone() />
                <main id="content" tabindex="-1">
                    <Hero owner=owner.clone() />
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
