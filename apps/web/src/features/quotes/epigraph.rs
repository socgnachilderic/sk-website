use leptos::prelude::*;

use super::QuoteView;

/// A quote set under a journey step: the text, then its author, work, date
/// and, for a translation, who translated it.
#[component]
pub(crate) fn Epigraph(quote: QuoteView) -> impl IntoView {
    let QuoteView {
        text,
        author,
        work,
        date,
        translation_note,
        ..
    } = quote;
    let after_work = [date, translation_note]
        .into_iter()
        .flatten()
        .fold(String::new(), |caption, part| caption + ", " + &part);

    view! {
        <figure class="epigraph">
            <blockquote>{text}</blockquote>
            <figcaption>
                {author}
                {work.map(|work| view! { ", "<cite>{work}</cite> })}
                {after_work}
            </figcaption>
        </figure>
    }
}
