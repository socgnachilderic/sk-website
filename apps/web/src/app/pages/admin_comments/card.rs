use leptos::prelude::*;

use super::judging::{Judging, signature};
use crate::features::discussion::{ModeratedView, State, Verdict};
use crate::features::document::ReaderBlocks;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

fn state_name(locale: Locale, state: State) -> &'static str {
    match state {
        State::Waiting => td_string!(locale, moderation.states.waiting),
        State::Published => td_string!(locale, moderation.states.published),
        State::Hidden => td_string!(locale, moderation.states.hidden),
    }
}

/// A comment, what readers reported about it, and what may be decided.
#[component]
pub(super) fn CommentCard(line: ModeratedView, judging: Judging) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let ModeratedView {
        comment,
        state,
        author_blocked,
        is_answer,
        about,
        reports,
        ..
    } = line.clone();
    let named = line.clone();
    let at = comment.at;
    let when = move || {
        let clock = at.shown(hydrated.get());
        format!(
            "{} · {}",
            clock.day.written(i18n.get_locale()),
            clock.time()
        )
    };

    // On its page while it is read there.
    let about = match about {
        Some((title, address)) => {
            let href = if state == State::Published {
                format!("{address}#comment-{}", comment.id)
            } else {
                address
            };

            view! {
                <a href=href>
                    {move || t_string!(i18n, moderation.about, title = title.clone()).to_string()}
                </a>
            }
            .into_any()
        }
        None => view! { <span>{move || t_string!(i18n, moderation.unpublished)}</span> }.into_any(),
    };

    let body = comment.body.map(|body| {
        view! {
            <div class="prose comment-text" lang=body.language.code()>
                <ReaderBlocks blocks=body.blocks />
            </div>
        }
    });

    view! {
        <article class="moderated">
            <header>
                <strong>{move || signature(&named, i18n.get_locale())}</strong>
                <span class="comment-mark" class:waiting=state == State::Waiting>
                    {move || state_name(i18n.get_locale(), state)}
                </span>
                {is_answer
                    .then(|| view! { <span class="comment-mark">{move || t_string!(i18n, moderation.answer)}</span> })}
                {author_blocked
                    .then(|| view! {
                        <span class="comment-mark waiting">{move || t_string!(i18n, moderation.blocked)}</span>
                    })}
            </header>
            <p class="t-sub">{about} " · " <time datetime=at.iso()>{when}</time></p>
            {body}
            {(!reports.is_empty()).then(|| view! { <Reports reports /> })}
            <Decisions line judging />
        </article>
    }
}

#[component]
fn Reports(reports: Vec<String>) -> impl IntoView {
    let i18n = use_i18n();
    let count = reports.len();

    view! {
        <div class="moderated-reports">
            <strong>{move || t_string!(i18n, moderation.reports, count = count).to_string()}</strong>
            <ul>
                {reports
                    .into_iter()
                    .map(|reason| {
                        view! {
                            <li>
                                {move || {
                                    if reason.is_empty() {
                                        t_string!(i18n, moderation.no_reason).to_owned()
                                    } else {
                                        reason.clone()
                                    }
                                }}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}

/// The buttons that fit where the comment stands, the likeliest last.
#[component]
fn Decisions(line: ModeratedView, judging: Judging) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let disabled = move || !hydrated.get() || judging.sending.get();
    let can_block = line.account.is_some();
    let author_blocked = line.author_blocked;
    let (state, reported) = (line.state, !line.reports.is_empty());
    let line = StoredValue::new(line);
    let decide = move |verdict: Verdict| {
        move |_| line.with_value(|line| judging.decide(line, verdict, i18n.get_locale_untracked()))
    };
    let ask = move |dialog: RwSignal<bool>| {
        move |_| {
            judging.line.set(Some(line.get_value()));
            dialog.set(true);
        }
    };

    view! {
        <footer class="moderated-actions">
            {can_block
                .then(|| {
                    if author_blocked {
                        view! {
                            <button
                                class="btn btn-line btn-sm"
                                type="button"
                                disabled=disabled
                                on:click=move |_| {
                                    line.with_value(|line| judging.unblock(line, i18n.get_locale_untracked()));
                                }
                            >
                                {move || t_string!(i18n, moderation.unblock)}
                            </button>
                        }
                            .into_any()
                    } else {
                        view! {
                            <button
                                class="btn btn-line btn-sm danger"
                                type="button"
                                aria-haspopup="dialog"
                                disabled=disabled
                                on:click=ask(judging.blocking)
                            >
                                {move || t_string!(i18n, moderation.block)}
                            </button>
                        }
                            .into_any()
                    }
                })}
            <button
                class="btn btn-line btn-sm danger"
                type="button"
                aria-haspopup="dialog"
                disabled=disabled
                on:click=ask(judging.removing)
            >
                {move || t_string!(i18n, moderation.remove)}
            </button>
            {(state != State::Hidden)
                .then(|| view! {
                    <button class="btn btn-line btn-sm" type="button" disabled=disabled on:click=decide(Verdict::Hide)>
                        {move || t_string!(i18n, moderation.hide)}
                    </button>
                })}
            {(state == State::Published && reported)
                .then(|| view! {
                    <button class="btn btn-sm" type="button" disabled=disabled on:click=decide(Verdict::Keep)>
                        {move || t_string!(i18n, moderation.keep)}
                    </button>
                })}
            {(state != State::Published)
                .then(|| view! {
                    <button class="btn btn-sm" type="button" disabled=disabled on:click=decide(Verdict::Publish)>
                        {move || t_string!(i18n, moderation.publish)}
                    </button>
                })}
        </footer>
    }
}
