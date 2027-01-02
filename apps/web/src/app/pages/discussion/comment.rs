use leptos::prelude::*;

use super::actions::Actions;
use super::talk::Talk;
use crate::features::discussion::CommentView;
use crate::features::document::ReaderBlocks;
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// A comment: who wrote it and when, over what they say and what its reader
/// may do about it.
#[component]
pub(super) fn Comment(talk: Talk, comment: CommentView, root: String) -> impl IntoView {
    let i18n = use_i18n();
    let anchor = format!("comment-{}", comment.id);

    let Some(body) = comment.body.clone() else {
        return view! {
            <p class="comment-gone" id=anchor>{move || t_string!(i18n, discussion.gone)}</p>
        }
        .into_any();
    };

    let hydrated = use_hydrated();
    let CommentView {
        author,
        by_owner,
        mine,
        at,
        edited,
        waiting,
        ..
    } = comment.clone();
    let when = move || {
        let clock = at.shown(hydrated.get());
        t_string!(
            i18n,
            discussion.on,
            day = clock.day.written(i18n.get_locale()),
            time = clock.time()
        )
        .to_string()
    };

    view! {
        <article class="comment" id=anchor>
            <header>
                <strong>
                    {move || {
                        author.clone().unwrap_or_else(|| t_string!(i18n, discussion.former).to_owned())
                    }}
                </strong>
                {by_owner.then(|| view! { <span class="comment-mark">{move || t_string!(i18n, discussion.owner)}</span> })}
                {(mine && !by_owner)
                    .then(|| view! { <span class="comment-mark">{move || t_string!(i18n, discussion.you)}</span> })}
                {waiting
                    .then(|| view! {
                        <span class="comment-mark waiting">{move || t_string!(i18n, discussion.waiting)}</span>
                    })}
                <time datetime=at.iso()>{when}</time>
                {edited.then(|| view! { <span class="comment-edited">{move || t_string!(i18n, discussion.edited)}</span> })}
            </header>
            <div class="prose comment-text" lang=body.language.code()>
                <ReaderBlocks blocks=body.blocks />
            </div>
            <Actions talk comment root />
        </article>
    }
    .into_any()
}
