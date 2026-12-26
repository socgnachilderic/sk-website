//! Saving on demand, for a text live as soon as it is saved: the button,
//! Ctrl/⌘ S, and where saving stands. The editors of case studies, pages,
//! copy and profile share it.

use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;
use crate::shared::leave_guard::LeaveGuard;
use crate::shared::saving::Saving;

/// Where saving stands, over a count of edits: any count but the one last
/// saved is a change.
#[derive(Debug, Clone, Copy)]
pub(super) struct OnDemand {
    status: RwSignal<Saving>,
    edits: Signal<u32>,
    saved: RwSignal<u32>,
}

impl OnDemand {
    pub(super) fn new(edits: impl Into<Signal<u32>>) -> Self {
        let edits = edits.into();
        let status = RwSignal::new(Saving::Clean);
        let saved = RwSignal::new(edits.get_untracked());
        Effect::new(move |_| {
            let edits = edits.get();

            if edits != saved.get_untracked() && status.get_untracked() != Saving::Pending {
                status.set(Saving::Changed);
            }
        });
        Self {
            status,
            edits,
            saved,
        }
    }

    /// Whether a change is not saved.
    pub(super) fn changed(self) -> bool {
        self.status.with(Saving::unsaved)
    }

    /// Leaving the page while a change is not saved is asked first.
    pub(super) fn guard(self) -> LeaveGuard {
        LeaveGuard::new(Signal::derive(move || self.changed()))
    }

    /// Sends what `content` gives, unless nothing changed, then runs `done`.
    pub(super) fn save<Sent: Future<Output = Result<(), AppError>> + 'static>(
        self,
        content: impl FnOnce() -> Result<Sent, AppError>,
        done: impl FnOnce() + 'static,
    ) {
        if !matches!(
            self.status.get_untracked(),
            Saving::Changed | Saving::Failed(_)
        ) {
            return;
        }

        let sent = match content() {
            Ok(sent) => sent,
            Err(error) => {
                self.status.set(Saving::Failed(error));
                return;
            }
        };

        let edits = self.edits.get_untracked();
        self.status.set(Saving::Pending);
        spawn_local(async move {
            match sent.await {
                Ok(()) => {
                    self.saved.set(edits);

                    // Typed while it was sent: still a change.
                    if self.edits.get_untracked() == edits {
                        self.status.set(Saving::Saved(Moment::now()));
                    } else {
                        self.status.set(Saving::Changed);
                    }

                    done();
                }
                Err(error) => self.status.set(Saving::Failed(error)),
            }
        });
    }
}

/// The button that saves, which Ctrl/⌘ S presses wherever the focus is.
#[component]
pub(super) fn SaveButton(saving: OnDemand, save: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let shortcut = window_event_listener(leptos::ev::keydown, move |event| {
        if (event.ctrl_key() || event.meta_key()) && event.key().eq_ignore_ascii_case("s") {
            event.prevent_default();
            save.run(());
        }
    });
    on_cleanup(move || shortcut.remove());
    view! {
        <button
            class="btn"
            type="button"
            aria-keyshortcuts="Control+S Meta+S"
            disabled=move || !hydrated.get() || !saving.changed()
            on:click=move |_| save.run(())
        >
            {move || t_string!(i18n, entry.save)}
        </button>
    }
}

/// Where saving stands, read out when it changes.
#[component]
pub(super) fn SaveStatus(saving: OnDemand) -> impl IntoView {
    let i18n = use_i18n();
    let status = saving.status;
    let text = move || {
        let locale = i18n.get_locale();

        match status.get() {
            Saving::Clean => String::new(),
            Saving::Changed => td_string!(locale, entry.unsaved).to_owned(),
            Saving::Pending => td_string!(locale, writing.saving).to_owned(),
            Saving::Saved(at) => {
                td_string!(locale, entry.saved_at, time = at.local().time()).to_string()
            }
            Saving::Failed(error) => {
                td_string!(locale, writing.save_failed, reason = error.message(locale)).to_string()
            }
        }
    };
    view! {
        <p
            class="save-status"
            class:failed=move || matches!(status.get(), Saving::Failed(_))
            role="status"
        >
            {text}
        </p>
    }
}
