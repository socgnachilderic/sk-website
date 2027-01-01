use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::discussion::{
    CommentView, DiscussionView, correct_comment, report_comment, withdraw_comment, write_comment,
};
use crate::i18n::{Locale, td_string};
use crate::shared::error::AppError;

/// What a form writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Purpose {
    /// A comment of its own.
    Say,
    /// An answer to `to`, in the thread of `root`.
    Answer {
        to: String,
        root: String,
        name: String,
    },
    /// Another text for the reader's own comment.
    Correct { id: String },
}

/// What is open under a comment; one at a time in the whole discussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    Answer,
    Correct,
    Withdraw,
    Report,
}

/// The state of a discussion, and what its reader does in it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Talk {
    pub(super) view: RwSignal<DiscussionView>,
    /// The comment something is open under.
    pub(super) open: RwSignal<Option<(String, Panel)>>,
    /// What is typed in the open panel.
    pub(super) text: RwSignal<String>,
    pub(super) sending: RwSignal<bool>,
    /// Why the last try was refused, and what it was about.
    pub(super) refused: RwSignal<Option<String>>,
    /// What was just done.
    pub(super) notice: RwSignal<Option<String>>,
}

impl Talk {
    pub(super) fn new(discussion: DiscussionView) -> Self {
        Self {
            view: RwSignal::new(discussion),
            open: RwSignal::new(None),
            text: RwSignal::new(String::new()),
            sending: RwSignal::new(false),
            refused: RwSignal::new(None),
            notice: RwSignal::new(None),
        }
    }

    /// Opens `panel` under a comment, or closes it when it was open.
    pub(super) fn toggle(self, id: &str, panel: Panel, text: String) {
        let asked = Some((id.to_owned(), panel));
        let closes = self.open.with_untracked(|open| *open == asked);
        self.refused.set(None);
        self.notice.set(None);
        self.text.set(text);
        self.open.set(if closes { None } else { asked });
    }

    pub(super) fn close(self) {
        self.open.set(None);
        self.refused.set(None);
    }

    pub(super) fn is_open(self, id: &str, panel: Panel) -> bool {
        self.open.with(|open| {
            open.as_ref()
                .is_some_and(|(held, shown)| held == id && *shown == panel)
        })
    }

    /// Sends what `text` holds, and empties it once it is kept.
    pub(super) fn send(self, purpose: Purpose, text: RwSignal<String>, locale: Locale) {
        let typed = text.get_untracked();
        let target = self.view.with_untracked(|view| view.target.clone());
        self.run(locale, async move {
            let (kept, root) = match purpose {
                Purpose::Say => (write_comment(target, None, typed, locale).await?, None),
                Purpose::Answer { to, root, .. } => (
                    write_comment(target, Some(to), typed, locale).await?,
                    Some(root),
                ),
                Purpose::Correct { id } => {
                    let kept = correct_comment(id, typed).await?;
                    text.try_set(String::new());
                    self.view.try_update(|view| view.replace(kept));
                    return Ok(None);
                }
            };

            text.try_set(String::new());
            Ok(self.keep(kept, root.as_deref(), locale))
        });
    }

    /// Shows a new comment, and says when it waits.
    fn keep(self, comment: CommentView, root: Option<&str>, locale: Locale) -> Option<String> {
        let waits = comment.waiting;
        self.view.try_update(|view| view.add(comment, root));
        waits.then(|| td_string!(locale, discussion.waiting_note).to_owned())
    }

    pub(super) fn withdraw(self, id: String, locale: Locale) {
        self.run(locale, async move {
            withdraw_comment(id.clone()).await?;
            self.view.try_update(|view| view.take_off(&id));
            Ok(None)
        });
    }

    pub(super) fn report(self, id: String, locale: Locale) {
        let reason = self.text.get_untracked();
        self.run(locale, async move {
            report_comment(id, reason).await?;
            Ok(Some(td_string!(locale, discussion.reported).to_owned()))
        });
    }

    /// Runs one act at a time: closes what was open once it is done, says why
    /// when it is refused.
    fn run(
        self,
        locale: Locale,
        act: impl Future<Output = Result<Option<String>, AppError>> + 'static,
    ) {
        if self.sending.get_untracked() {
            return;
        }

        self.sending.set(true);
        self.refused.set(None);
        self.notice.set(None);
        spawn_local(async move {
            let done = act.await;
            // The page may be gone by then.
            self.sending.try_set(false);

            match done {
                Ok(notice) => {
                    self.open.try_set(None);
                    self.notice.try_set(notice);
                }
                Err(error) => {
                    self.refused.try_set(Some(error.message(locale)));
                }
            }
        });
    }
}
