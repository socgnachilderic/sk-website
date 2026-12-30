use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_i18n::I18nContext;

use crate::i18n::{Locale, use_i18n};
use crate::shared::components::Toaster;
use crate::shared::error::AppError;

/// One change being sent about a project: whether it is on its way, and why
/// it was refused. The project is read again once it is done.
#[derive(Clone, Copy)]
pub(super) struct Doing {
    pub(super) pending: RwSignal<bool>,
    pub(super) refused: RwSignal<Option<String>>,
    changed: Callback<()>,
    toaster: Toaster,
    i18n: I18nContext<Locale>,
}

impl Doing {
    pub(super) fn new(changed: Callback<()>) -> Self {
        Self {
            pending: RwSignal::new(false),
            refused: RwSignal::new(None),
            changed,
            toaster: Toaster::use_toaster(),
            i18n: use_i18n(),
        }
    }

    /// Sends the change; `open`, the window it was asked in, closes on
    /// success, and tells what went wrong otherwise.
    pub(super) fn send(
        self,
        open: RwSignal<bool>,
        said: &'static str,
        change: impl Future<Output = Result<(), AppError>> + 'static,
    ) {
        let toaster = self.toaster;
        let locale = self.i18n.get_locale_untracked();
        self.pending.set(true);
        self.refused.set(None);
        spawn_local(async move {
            let done = change.await;
            // The page may have been drawn again, or left, meanwhile.
            self.pending.try_set(false);

            match done {
                Ok(()) => {
                    open.try_set(false);
                    toaster.say(said.to_owned());
                    self.changed.try_run(());
                }
                Err(error) => {
                    let message = error.message(locale);

                    // Without a window to tell it in, the refusal is a toast.
                    if open.try_get_untracked() == Some(true) {
                        self.refused.try_set(Some(message));
                    } else {
                        toaster.fail(message);
                    }
                }
            }
        });
    }
}
