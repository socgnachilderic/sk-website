use leptos::prelude::*;

use super::book_entry::BookEntry;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::features::reading::fetch_reading_notebook;
use crate::i18n::{t_string, use_i18n};

/// The notebook, in its order.
#[component]
pub(crate) fn ReadingPage() -> impl IntoView {
    let i18n = use_i18n();
    let books = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_reading_notebook(lang.code().to_owned()),
    );
    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, reading.title, name = &name).to_string());
            view! {
                <PageMeta title page=Some(Page::Reading) />
                <SiteHeader owner=owner.clone() />
                <main class="reading layout-container" id="content" tabindex="-1">
                    <header class="projects-intro">
                        <span class="layer">{move || t_string!(i18n, reading.kicker)}</span>
                        <h1>{move || t_string!(i18n, reading.heading)}</h1>
                        <p>{move || t_string!(i18n, reading.lede)}</p>
                    </header>
                    <Transition>
                        {move || Suspend::new(async move {
                            match books.await {
                                Ok(books) if books.is_empty() => view! {
                                    <p class="projects-note">{move || t_string!(i18n, reading.empty)}</p>
                                }.into_any(),
                                Ok(books) => view! {
                                    <ol class="reading-books">
                                        {books.into_iter().map(|book| view! { <BookEntry book /> }).collect_view()}
                                    </ol>
                                }.into_any(),
                                Err(_) => view! {
                                    <p class="projects-note" role="alert">{move || t_string!(i18n, reading.unavailable)}</p>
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
