use leptos::prelude::*;

use super::Draft;
use super::selection_tools::SelectionTools;
use super::telling_field::TellingField;
use crate::app::pages::presentations::kind_label;
use crate::features::presentations::SelectionView;
use crate::i18n::{t_string, use_i18n};

/// One subject in the presentation: what it is, its place, and how it is
/// told. A subject that left the catalogue or the projects says so, to be
/// removed.
#[component]
pub(super) fn SelectionCard(selection: SelectionView) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let key = Draft::key(&selection);
    let choice = draft.choice_of(&selection);
    let missing = choice.is_none();

    let (title, kind, detail, angles) = match choice {
        Some(choice) => (choice.title, choice.kind, choice.detail, choice.angles),
        None => (
            selection.slug.clone(),
            selection.subject.clone(),
            None,
            Vec::new(),
        ),
    };

    view! {
        <li class="selection-card" class:missing=missing>
            <div class="selection-head">
                <span class="selection-kind">{move || kind_label(i18n.get_locale(), &kind)}</span>
                <b>{title.clone()}</b>
                {detail.map(|detail| view! { <span class="selection-detail">{detail}</span> })}
                {missing
                    .then(|| {
                        view! {
                            <span class="selection-detail">
                                {move || t_string!(i18n, presentations.missing)}
                            </span>
                        }
                    })}
            </div>
            <SelectionTools key=key.clone() title />
            <TellingField key telling=selection.telling angles />
        </li>
    }
}
