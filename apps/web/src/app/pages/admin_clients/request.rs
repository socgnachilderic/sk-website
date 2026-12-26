use leptos::prelude::*;

use super::requests_page::Answering;
use crate::features::clients::{RequestState, RequestView};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

fn state(locale: Locale, state: RequestState) -> &'static str {
    match state {
        RequestState::Received => td_string!(locale, clients.states.received),
        RequestState::Accepted => td_string!(locale, clients.states.accepted),
        RequestState::Declined => td_string!(locale, clients.states.declined),
    }
}

/// A request in the prospect's words, and its two answers while it waits.
#[component]
pub(super) fn RequestCard(request: RequestView, answering: Answering) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let waiting = request.state == RequestState::Received;
    let RequestView {
        person,
        company,
        need,
        received,
        state: stands,
        language,
        ..
    } = request.clone();
    let answer = move |open: RwSignal<bool>| {
        let request = request.clone();
        move |_| {
            answering.request.set(Some(request.clone()));
            open.set(true);
        }
    };
    let mail_to = format!("mailto:{}", person.email);
    let actions = waiting.then(|| {
        view! {
            <footer class="request-foot">
                <button
                    class="btn btn-line"
                    type="button"
                    aria-haspopup="dialog"
                    disabled=move || !hydrated.get()
                    on:click=answer(answering.declining)
                >
                    {move || t_string!(i18n, clients.decline)}
                </button>
                <button
                    class="btn"
                    type="button"
                    aria-haspopup="dialog"
                    disabled=move || !hydrated.get()
                    on:click=answer(answering.accepting)
                >
                    {move || t_string!(i18n, clients.accept)}
                </button>
            </footer>
        }
    });

    view! {
        <article class="card request" class:answered=!waiting>
            <header class="card-head">
                <h2>
                    {person.full_name()}
                    {company.map(|company| view! { <small>{company}</small> })}
                </h2>
                <span class="card-note">{move || state(i18n.get_locale(), stands)}</span>
            </header>
            <div class="card-body">
                <p class="t-sub">
                    <a href=mail_to>{person.email}</a>
                    " · "
                    <time datetime=received.iso()>
                        {move || received.shown(hydrated.get()).day.written(i18n.get_locale())}
                    </time>
                </p>
                <p class="request-need" lang=language.code()>{need}</p>
            </div>
            {actions}
        </article>
    }
}
