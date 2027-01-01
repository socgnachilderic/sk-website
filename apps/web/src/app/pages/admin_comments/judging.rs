use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::discussion::{
    ModeratedView, State, Verdict, block_commenter, decide_comment, remove_comment,
    unblock_commenter,
};
use crate::i18n::{Locale, td_string};
use crate::shared::components::Toaster;
use crate::shared::error::AppError;

/// What the owner decides, page-wide: the cards come and go under a
/// `Transition`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Judging {
    /// The comment a dialog is about.
    pub(super) line: RwSignal<Option<ModeratedView>>,
    pub(super) removing: RwSignal<bool>,
    pub(super) blocking: RwSignal<bool>,
    pub(super) sending: RwSignal<bool>,
    toaster: Toaster,
    /// Reads the list again.
    judged: Callback<()>,
}

/// The name a comment is signed with.
pub(super) fn signature(line: &ModeratedView, locale: Locale) -> String {
    line.comment
        .author
        .clone()
        .unwrap_or_else(|| td_string!(locale, discussion.former).to_owned())
}

impl Judging {
    pub(super) fn new(judged: Callback<()>) -> Self {
        Self {
            line: RwSignal::new(None),
            removing: RwSignal::new(false),
            blocking: RwSignal::new(false),
            sending: RwSignal::new(false),
            toaster: Toaster::use_toaster(),
            judged,
        }
    }

    pub(super) fn decide(self, line: &ModeratedView, verdict: Verdict, locale: Locale) {
        let id = line.comment.id.clone();

        let done = match verdict {
            Verdict::Publish if line.state == State::Waiting => {
                td_string!(locale, moderation.published, name = signature(line, locale)).to_string()
            }
            Verdict::Publish => td_string!(locale, moderation.put_back).to_owned(),
            Verdict::Hide => td_string!(locale, moderation.hidden).to_owned(),
            Verdict::Keep => td_string!(locale, moderation.kept).to_owned(),
        };

        self.run(locale, done, decide_comment(id, verdict));
    }

    pub(super) fn remove(self, locale: Locale) {
        let Some(line) = self.line.get_untracked() else {
            return;
        };

        let done = td_string!(locale, moderation.removed).to_owned();
        self.run(locale, done, remove_comment(line.comment.id));
    }

    pub(super) fn block(self, hide_all: bool, locale: Locale) {
        let Some(line) = self.line.get_untracked() else {
            return;
        };

        let name = signature(&line, locale);

        if let Some(account) = line.account {
            let done = td_string!(locale, moderation.blocked_done, name = name).to_string();
            self.run(locale, done, block_commenter(account, hide_all));
        }
    }

    pub(super) fn unblock(self, line: &ModeratedView, locale: Locale) {
        let name = signature(line, locale);

        if let Some(account) = line.account.clone() {
            let done = td_string!(locale, moderation.unblocked_done, name = name).to_string();
            self.run(locale, done, unblock_commenter(account));
        }
    }

    fn run(
        self,
        locale: Locale,
        done: String,
        act: impl Future<Output = Result<(), AppError>> + 'static,
    ) {
        self.sending.set(true);
        spawn_local(async move {
            let judged = act.await;
            self.sending.try_set(false);

            match judged {
                Ok(()) => {
                    self.toaster.say(done);
                    self.judged.run(());
                }
                Err(error) => self.toaster.fail(error.message(locale)),
            }
        });
    }
}
