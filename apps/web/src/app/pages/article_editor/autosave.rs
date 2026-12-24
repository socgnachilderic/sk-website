//! The editor saves by itself: shortly after the owner stops typing, the
//! draft is saved as it stands. Readers keep what was published.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::blog::{Standing, save_article};
use crate::features::document::editor::Editing;
use crate::i18n::Locale;
use crate::shared::error::{AppError, Refusal};
use crate::shared::i18n::Moment;
use crate::shared::saving::{Quiet, Saving};

/// One language of an article being written.
#[derive(Debug, Clone, Copy)]
pub(super) struct Version {
    pub(super) id: StoredValue<String>,
    pub(super) language: StoredValue<Locale>,
    pub(super) title: RwSignal<String>,
    pub(super) summary: RwSignal<String>,
    pub(super) slug: RwSignal<String>,
    pub(super) standing: RwSignal<Standing>,
    /// Whether it exists on the server: a new translation does once saved.
    pub(super) saved: RwSignal<bool>,
    /// The text's blocks, kept aside: the version stays small to copy.
    editing: StoredValue<Editing>,
    pub(super) status: RwSignal<Saving>,
    quiet: Quiet,
}

impl Version {
    pub(super) fn new(
        id: String,
        language: Locale,
        (title, summary, slug): (String, String, String),
        standing: Standing,
        saved: bool,
        editing: Editing,
    ) -> Self {
        Self {
            id: StoredValue::new(id),
            language: StoredValue::new(language),
            title: RwSignal::new(title),
            summary: RwSignal::new(summary),
            slug: RwSignal::new(slug),
            standing: RwSignal::new(standing),
            saved: RwSignal::new(saved),
            editing: StoredValue::new(editing),
            status: RwSignal::new(Saving::Clean),
            quiet: Quiet::new(),
        }
    }

    /// Saves the draft as it stands; answers whether it was saved.
    pub(super) async fn save(self) -> bool {
        self.quiet.cancel();
        self.status.set(Saving::Pending);

        let body = match self.editing().document() {
            Ok(body) => body,
            Err(error) => {
                let refused = AppError::Refused(Refusal::Rule(error.to_string()));
                self.status.set(Saving::Failed(refused));
                return false;
            }
        };

        let result = save_article(
            self.id.get_value(),
            self.language.get_value(),
            self.title.get_untracked(),
            self.summary.get_untracked(),
            body,
        )
        .await;

        match result {
            Ok(saved) => {
                self.slug.set(saved.slug);
                self.saved.set(true);

                if self.standing.get_untracked() == Standing::Published {
                    self.standing.set(Standing::Changed);
                }

                self.status.set(Saving::Saved(Moment::now()));
                true
            }
            Err(error) => {
                self.status.set(Saving::Failed(error));
                false
            }
        }
    }

    pub(super) fn editing(self) -> Editing {
        self.editing.get_value()
    }

    /// Whether a change waits to be saved.
    pub(super) fn dirty(self) -> bool {
        self.status.with_untracked(Saving::unsaved)
    }
}

/// Saves `version` once it has been left alone for a moment.
pub(super) fn autosave(version: Version) {
    let watch = move || {
        version.title.track();
        version.summary.track();
        version.editing().edits.track();
    };
    version.quiet.save_after(watch, version.status, move || {
        spawn_local(async move {
            version.save().await;
        });
    });
}
