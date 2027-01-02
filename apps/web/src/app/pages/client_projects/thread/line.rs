use leptos::prelude::*;
use sk_document::web_runs;

use super::desk::ThreadLine;
use crate::features::clients::signed;
use crate::i18n::{t_string, use_i18n};

/// A message: who wrote it and when, over what they wrote.
#[component]
pub(super) fn Line(line: ThreadLine) -> impl IntoView {
    let i18n = use_i18n();
    let ThreadLine {
        message,
        day,
        time,
        is_first_new,
    } = line;
    let mine = message.mine;
    let client = message.client;
    let by = move || {
        if mine {
            return t_string!(i18n, messages.you).to_owned();
        }

        signed(client.as_deref(), i18n.get_locale())
    };
    let text = web_runs(&message.text)
        .into_iter()
        .map(|run| {
            if run.is_link {
                let address = run.text.to_owned();
                let shown = address.clone();
                view! {
                    <a href=address target="_blank" rel="noopener noreferrer nofollow">{shown}</a>
                }
                .into_any()
            } else {
                run.text.to_owned().into_any()
            }
        })
        .collect_view();

    view! {
        <li class="message" class:mine=mine>
            {day.map(|day| view! { <p class="thread-day">{move || day.written(i18n.get_locale())}</p> })}
            {is_first_new.then(|| view! { <p class="thread-new">{move || t_string!(i18n, messages.unread)}</p> })}
            <p class="t-sub">
                {by}
                " · "
                <time datetime=message.at.iso()>{time}</time>
            </p>
            <div class="message-text">{text}</div>
        </li>
    }
}
