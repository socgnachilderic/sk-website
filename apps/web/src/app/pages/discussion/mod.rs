//! What readers say under an article: the comments, each with its answers,
//! and the field that adds one. Drawn from the page's own answer, then kept
//! up to date as the reader writes.

mod actions;
mod comment;
mod form;
mod talk;

use leptos::prelude::*;

use self::comment::Comment;
use self::form::CommentForm;
use self::talk::{Purpose, Talk};
use crate::app::routes::Page;
use crate::features::discussion::{DiscussionView, Standing};
use crate::i18n::{t_string, use_i18n};

#[component]
pub(super) fn Discussion(discussion: DiscussionView) -> impl IntoView {
    let i18n = use_i18n();
    let standing = discussion.standing;
    let talk = Talk::new(discussion);
    let count = Memo::new(move |_| talk.view.with(DiscussionView::count));

    view! {
        <section class="discussion layout-container" id="comments" aria-labelledby="comments-title">
            <header class="discussion-head">
                <h2 id="comments-title">
                    {move || t_string!(i18n, discussion.heading)}
                    " "
                    {move || (count.get() > 0).then(|| view! { <small>{count}</small> })}
                </h2>
                {(standing == Standing::Newcomer)
                    .then(|| view! { <p>{move || t_string!(i18n, discussion.newcomer)}</p> })}
            </header>
            <div class="discussion-body">
                <Threads talk />
                <p class="discussion-notice" role="status">{move || talk.notice.get()}</p>
                {match standing {
                    Standing::Visitor => view! { <Invite /> }.into_any(),
                    Standing::Blocked => {
                        view! { <p class="discussion-aside">{move || t_string!(i18n, discussion.blocked)}</p> }
                            .into_any()
                    }
                    Standing::Newcomer | Standing::Trusted => {
                        view! { <CommentForm talk purpose=Purpose::Say text=RwSignal::new(String::new()) /> }
                            .into_any()
                    }
                }}
            </div>
        </section>
    }
}

/// The comments, the oldest first. Drawn again when one is added or changed:
/// what is being typed is held by the discussion, not by the row.
#[component]
fn Threads(talk: Talk) -> impl IntoView {
    let i18n = use_i18n();

    move || {
        let threads = talk.view.with(|view| view.threads.clone());

        if threads.is_empty() {
            return view! {
                <p class="discussion-aside">{move || t_string!(i18n, discussion.empty)}</p>
            }
            .into_any();
        }

        let threads = threads
            .into_iter()
            .map(|thread| {
                let root = thread.comment.id.clone();
                let answers = thread
                    .answers
                    .into_iter()
                    .map(|answer| view! { <li><Comment talk comment=answer root=root.clone() /></li> })
                    .collect::<Vec<_>>();
                let answers =
                    (!answers.is_empty()).then(|| view! { <ol class="answers">{answers}</ol> });
                view! {
                    <li>
                        <Comment talk comment=thread.comment root=root.clone() />
                        {answers}
                    </li>
                }
            })
            .collect_view();
        view! { <ol class="threads">{threads}</ol> }.into_any()
    }
}

/// A visitor reads; writing takes an account.
#[component]
fn Invite() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <div class="discussion-invite">
            <p>{move || t_string!(i18n, discussion.invite)}</p>
            <div>
                <a class="btn" href=move || Page::Join.path(i18n.get_locale())>
                    {move || t_string!(i18n, discussion.join)}
                </a>
                <a class="btn btn-line" href=move || Page::SignIn.path(i18n.get_locale())>
                    {move || t_string!(i18n, discussion.sign_in)}
                </a>
            </div>
        </div>
    }
}
