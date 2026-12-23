//! Where an editor's saving stands, and the quiet moment an autosave
//! waits for. The presentations, articles and case studies editors share
//! them.

use std::time::Duration;

use leptos::prelude::*;

use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

/// How long an editor waits after the last change before saving.
pub(crate) const QUIET: Duration = Duration::from_millis(900);

/// Where saving stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Saving {
    /// Nothing written since the editor opened or last saved.
    Clean,
    /// Changes not saved yet, for an editor that saves on demand.
    Changed,
    /// A change waits to be saved, or is being saved.
    Pending,
    Saved(Moment),
    /// Why the last save failed.
    Failed(AppError),
}

impl Saving {
    /// Whether a change is not saved yet.
    pub(crate) fn unsaved(&self) -> bool {
        matches!(self, Self::Changed | Self::Pending | Self::Failed(_))
    }

    /// Where saving stands after `result`.
    pub(crate) fn after<T>(result: &Result<T, AppError>) -> Self {
        match result {
            Ok(_) => Self::Saved(Moment::now()),
            Err(error) => Self::Failed(error.clone()),
        }
    }
}

/// The wait for a quiet moment: each change starts it again, and a save
/// made on demand cancels it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Quiet(StoredValue<u32>);

impl Quiet {
    pub(crate) fn new() -> Self {
        Self(StoredValue::new(0))
    }

    /// Forgets the save waiting for the quiet moment.
    pub(crate) fn cancel(self) {
        self.0.update_value(|generation| *generation += 1);
    }

    /// Runs `save` once the signals `watch` reads have been left alone for
    /// [`QUIET`]; `status` reads `Pending` meanwhile. Opening the editor is
    /// not a change.
    pub(crate) fn save_after(
        self,
        watch: impl Fn() + 'static,
        status: RwSignal<Saving>,
        save: impl Fn() + Copy + 'static,
    ) {
        Effect::new(move |opened: Option<()>| {
            watch();

            if opened.is_none() {
                return;
            }

            self.cancel();
            let mine = self.0.get_value();
            status.set(Saving::Pending);
            set_timeout(
                move || {
                    if self.0.get_value() == mine {
                        save();
                    }
                },
                QUIET,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_waiting_or_refused_is_unsaved() {
        assert!(Saving::Pending.unsaved());
        assert!(Saving::Changed.unsaved());
        assert!(Saving::Failed(AppError::Failed).unsaved());
        assert!(!Saving::Clean.unsaved());
    }

    #[test]
    fn a_failed_save_keeps_its_reason() {
        let failed: Result<(), AppError> = Err(AppError::Unreachable);

        assert_eq!(
            Saving::after(&failed),
            Saving::Failed(AppError::Unreachable)
        );
    }
}
