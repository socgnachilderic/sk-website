use leptos::prelude::*;

use crate::features::reading::BookView;
use crate::i18n::{t_string, use_i18n};

/// A book: its title and author, the passage kept, and what the owner took
/// from it.
#[component]
pub(super) fn BookEntry(book: BookView) -> impl IntoView {
    let i18n = use_i18n();
    let anchor = book.anchor();
    let BookView {
        title,
        author,
        finished,
        note,
        passage,
        passage_date,
        translation_note,
        ..
    } = book;
    view! {
        <li class="reading-book" id=anchor>
            <header>
                <h2><cite>{title}</cite></h2>
                <p>
                    {author}
                    {finished.map(|year| view! {
                        <span>{move || t_string!(i18n, reading.finished, year = year)}</span>
                    })}
                </p>
            </header>
            <figure>
                <blockquote><p>{passage}</p></blockquote>
                {(passage_date.is_some() || translation_note.is_some()).then(|| view! {
                    <figcaption>
                        {passage_date}
                        {translation_note.map(|note| view! { <span>{note}</span> })}
                    </figcaption>
                })}
            </figure>
            {note.map(|note| view! { <p class="reading-note">{note}</p> })}
        </li>
    }
}
