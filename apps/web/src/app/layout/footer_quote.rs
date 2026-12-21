use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::routes::reading_book;
use crate::features::reading::{BookView, fetch_footer_quote};
use crate::i18n::{t_string, use_i18n};

/// A passage of the reading notebook, drawn anew on each visit, leading to
/// its book. Nothing while the notebook is empty.
///
/// It is fetched in the browser once the page is live, by an effect (which
/// never runs on the server) into a plain signal. A resource drawn at
/// random on the server could not be found again while hydrating (another
/// passage, or none, met the server's: « expected a marker node, found
/// figure »), and a browser-only resource read here, inside a page's
/// `Transition`, held that page back on the server.
#[component]
pub(super) fn FooterQuote() -> impl IntoView {
    let i18n = use_i18n();
    let passage = RwSignal::new(None::<BookView>);
    Effect::new(move |_| {
        let lang = i18n.get_locale().code().to_owned();
        spawn_local(async move {
            if let Ok(found) = fetch_footer_quote(lang).await {
                // The page may be gone by then.
                let _ = passage.try_set(found);
            }
        });
    });
    move || passage.get().map(|book| view! { <Passage book /> })
}

#[component]
fn Passage(book: BookView) -> impl IntoView {
    let i18n = use_i18n();
    let href = {
        let anchor = book.anchor();
        move || reading_book(i18n.get_locale(), &anchor)
    };
    view! {
        <figure class="footer-quote">
            <blockquote>
                <p>{book.passage}</p>
            </blockquote>
            <figcaption>
                {format!("{}, ", book.author)}
                <cite>{book.title}</cite>
            </figcaption>
            <a class="layer footer-notebook" href=href>
                {move || t_string!(i18n, footer.reading)}
            </a>
        </figure>
    }
}
