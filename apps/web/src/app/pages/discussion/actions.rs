use leptos::prelude::*;

use super::form::CommentForm;
use super::talk::{Panel, Purpose, Talk};
use crate::features::discussion::{CommentView, Standing};
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// What the reader may do about a comment, and what they opened under it.
#[component]
pub(super) fn Actions(talk: Talk, comment: CommentView, root: String) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let standing = talk.view.with_untracked(|view| view.standing);
    let writes = matches!(standing, Standing::Newcomer | Standing::Trusted);
    let CommentView {
        id,
        author,
        by_owner,
        mine,
        waiting,
        correction,
        ..
    } = comment;
    let source = correction.as_ref().map(|(source, _)| source.clone());
    let until = correction.map(|(_, until)| until);
    let button = {
        let id = id.clone();
        move |panel: Panel, text: Option<String>| {
            let (opens, shown) = (id.clone(), id.clone());
            view! {
                <button
                    type="button"
                    disabled=move || !hydrated.get()
                    aria-expanded=move || talk.is_open(&shown, panel).to_string()
                    on:click=move |_| talk.toggle(&opens, panel, text.clone().unwrap_or_default())
                >
                    {move || match panel {
                        Panel::Answer => t_string!(i18n, discussion.answer),
                        Panel::Correct => t_string!(i18n, discussion.correct),
                        Panel::Withdraw => t_string!(i18n, discussion.withdraw),
                        Panel::Report => t_string!(i18n, discussion.report),
                    }}
                </button>
            }
        }
    };
    let answers = (writes && !waiting).then(|| button(Panel::Answer, None));
    let corrects = source.map(|source| button(Panel::Correct, Some(source)));
    let withdraws = mine.then(|| button(Panel::Withdraw, None));
    let reports = (!mine && !by_owner).then(|| button(Panel::Report, None));
    let limit = until.map(|until| {
        view! {
            <small>
                {move || {
                    let time = until.shown(hydrated.get()).time();
                    t_string!(i18n, discussion.correct_until, time = time).to_string()
                }}
            </small>
        }
    });
    let opened = move || {
        let panel = talk.open.with(|open| {
            open.as_ref()
                .filter(|(held, _)| *held == id)
                .map(|(_, panel)| *panel)
        })?;
        let id = id.clone();
        Some(match panel {
            Panel::Answer => {
                let purpose = Purpose::Answer {
                    to: id,
                    root: root.clone(),
                    name: author
                        .clone()
                        .unwrap_or_else(|| t_string!(i18n, discussion.former).to_owned()),
                };
                view! { <CommentForm talk purpose text=talk.text /> }.into_any()
            }
            Panel::Correct => {
                view! { <CommentForm talk purpose=Purpose::Correct { id } text=talk.text /> }
                    .into_any()
            }
            Panel::Withdraw => view! { <Withdraw talk id /> }.into_any(),
            Panel::Report => view! { <Report talk id /> }.into_any(),
        })
    };

    view! {
        <div class="comment-actions">{answers} {corrects} {withdraws} {reports} {limit}</div>
        {opened}
    }
}

#[component]
fn Withdraw(talk: Talk, id: String) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <div class="comment-form" role="group">
            <p>
                <strong>{move || t_string!(i18n, discussion.withdraw_title)}</strong>
                " "
                {move || t_string!(i18n, discussion.withdraw_lead)}
            </p>
            <p class="comment-refused" role="alert">{move || talk.refused.get()}</p>
            <div class="comment-send">
                <button class="btn btn-line" type="button" on:click=move |_| talk.close()>
                    {move || t_string!(i18n, discussion.cancel)}
                </button>
                <button
                    class="btn"
                    type="button"
                    disabled=move || talk.sending.get()
                    on:click=move |_| talk.withdraw(id.clone(), i18n.get_locale_untracked())
                >
                    {move || t_string!(i18n, discussion.withdraw)}
                </button>
            </div>
        </div>
    }
}

#[component]
fn Report(talk: Talk, id: String) -> impl IntoView {
    let i18n = use_i18n();
    let field = format!("report-{id}");

    view! {
        <form
            class="comment-form"
            on:submit=move |event| {
                event.prevent_default();
                talk.report(id.clone(), i18n.get_locale_untracked());
            }
        >
            <p>
                <strong>{move || t_string!(i18n, discussion.report_title)}</strong>
                " "
                {move || t_string!(i18n, discussion.report_lead)}
            </p>
            <label for=field.clone()>{move || t_string!(i18n, discussion.reason)}</label>
            <textarea
                id=field
                rows="2"
                maxlength="500"
                autofocus
                prop:value=move || talk.text.get()
                on:input=move |event| talk.text.set(event_target_value(&event))
            />
            <p class="comment-refused" role="alert">{move || talk.refused.get()}</p>
            <div class="comment-send">
                <button class="btn btn-line" type="button" on:click=move |_| talk.close()>
                    {move || t_string!(i18n, discussion.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || talk.sending.get()>
                    {move || t_string!(i18n, discussion.report)}
                </button>
            </div>
        </form>
    }
}
