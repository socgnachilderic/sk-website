use leptos::prelude::*;

use crate::app::routes::reading_book;
use crate::features::reading::{BookView, fetch_footer_quote};
use crate::i18n::{t_string, use_i18n};

/// A passage of the reading notebook, drawn anew on each visit, leading to
/// its book. Nothing while the notebook is empty.
#[component]
pub(super) fn FooterQuote() -> impl IntoView {
    let i18n = use_i18n();
    let quote = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_footer_quote(lang.code().to_owned()),
    );
    view! {
        <Transition>
            {move || Suspend::new(async move {
                quote.await.ok().flatten().map(|book| view! { <Passage book /> })
            })}
        </Transition>
    }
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
                <span>{format!("{},", book.author)}</span>
                <a class="pencil" href=href>
                    <cite>{book.title}</cite>
                </a>
                <small>{move || t_string!(i18n, footer.from_notebook)}</small>
            </figcaption>
        </figure>
    }
}
