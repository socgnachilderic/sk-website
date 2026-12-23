use leptos::prelude::*;

use crate::features::presentations::{ChoiceView, EditorView, SelectionView, Telling};
use crate::i18n::Locale;

/// The presentation being edited, shared by the editor's parts.
#[derive(Debug, Clone, Copy)]
pub(super) struct Draft {
    pub(super) id: StoredValue<String>,
    /// The language last saved: the choices are named in it.
    pub(super) saved_language: StoredValue<Locale>,
    /// The code chosen in the language control.
    pub(super) language: RwSignal<String>,
    pub(super) title: RwSignal<String>,
    pub(super) hook: RwSignal<String>,
    /// In the order the recruiter reads them.
    pub(super) selections: RwSignal<Vec<SelectionView>>,
    /// Counts the changes made without drawing the list again.
    pub(super) edits: RwSignal<u32>,
    pub(super) choices: StoredValue<Vec<ChoiceView>>,
}

impl Draft {
    pub(super) fn new(editor: EditorView) -> Self {
        let presentation = editor.presentation;
        Self {
            id: StoredValue::new(presentation.id),
            saved_language: StoredValue::new(presentation.language),
            language: RwSignal::new(presentation.language.code().to_owned()),
            title: RwSignal::new(presentation.title),
            hook: RwSignal::new(presentation.hook.unwrap_or_default()),
            selections: RwSignal::new(presentation.selections),
            edits: RwSignal::new(0),
            choices: StoredValue::new(editor.choices),
        }
    }

    pub(super) fn use_draft() -> Self {
        expect_context()
    }

    /// The language chosen: the control offers the site's languages only.
    pub(super) fn chosen_language(self) -> Locale {
        self.language.get_untracked().parse().unwrap_or_default()
    }

    /// Names a selection among the others.
    pub(super) fn key(selection: &SelectionView) -> String {
        format!("{}:{}", selection.subject, selection.slug)
    }

    /// What a selection was chosen from; `None` once it left the catalogue
    /// or the projects.
    pub(super) fn choice_of(self, selection: &SelectionView) -> Option<ChoiceView> {
        self.choices
            .with_value(|choices| choices.iter().find(|choice| choice.is(selection)).cloned())
    }

    pub(super) fn is_chosen(self, choice: &ChoiceView) -> bool {
        self.selections
            .with(|selections| selections.iter().any(|selection| choice.is(selection)))
    }

    /// Where the selection named `key` stands, while it is there.
    pub(super) fn position(self, key: &str) -> Option<usize> {
        self.selections.with(|selections| {
            selections
                .iter()
                .position(|selection| Self::key(selection) == key)
        })
    }

    pub(super) fn add(self, choice: &ChoiceView) {
        if self.is_chosen(choice) {
            return;
        }

        self.selections.update(|selections| {
            selections.push(SelectionView {
                subject: choice.subject.clone(),
                slug: choice.slug.clone(),
                telling: Telling::AsCatalogued,
            });
        });
    }

    pub(super) fn remove(self, key: &str) {
        self.selections
            .update(|selections| selections.retain(|selection| Self::key(selection) != key));
    }

    /// Moves a selection one place up, or down.
    pub(super) fn shift(self, key: &str, up: bool) {
        self.selections.update(|selections| {
            let Some(from) = selections
                .iter()
                .position(|selection| Self::key(selection) == key)
            else {
                return;
            };

            let to = if up {
                from.checked_sub(1)
            } else {
                Some(from + 1)
            };

            if let Some(to) = to.filter(|&to| to < selections.len()) {
                selections.swap(from, to);
            }
        });
    }

    /// Changes how a selection is told, without drawing the list again.
    pub(super) fn tell(self, key: &str, telling: Telling) {
        self.selections.update_untracked(|selections| {
            if let Some(selection) = selections
                .iter_mut()
                .find(|selection| Self::key(selection) == key)
            {
                selection.telling = telling;
            }
        });
        self.edits.update(|edits| *edits += 1);
    }
}
