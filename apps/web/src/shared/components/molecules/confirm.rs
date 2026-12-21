use leptos::prelude::*;

use super::Dialog;
use crate::i18n::{t_string, use_i18n};

/// How sure the owner must be before an action runs: a yes or no for what
/// can be taken back (the trash restores), the name of the thing typed out
/// for what cannot (a deletion for good), so a slip of the hand never
/// destroys anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Assurance {
    /// A yes or no.
    Answer,
    /// This text, typed exactly.
    Typed(String),
}

impl Assurance {
    /// Whether `typed` answers it.
    pub(crate) fn is_met_by(&self, typed: &str) -> bool {
        match self {
            Self::Answer => true,
            Self::Typed(expected) => typed.trim() == expected.trim(),
        }
    }
}

/// A modal that asks before an action runs, says what will happen, and runs
/// `confirmed` once the owner agreed. It closes itself; the action tells its
/// outcome through the toaster.
#[component]
pub(crate) fn ConfirmDialog(
    /// Whether it is open.
    open: RwSignal<bool>,
    /// The identifier its title is named by.
    #[prop(into)]
    id: String,
    /// The question: what is about to happen, to what.
    #[prop(into)]
    title: Signal<String>,
    /// What it means: where the thing goes, whether it comes back.
    #[prop(into)]
    lead: Signal<String>,
    /// The button that agrees, named after the action.
    #[prop(into)]
    confirm: Signal<String>,
    /// What the owner must give before it runs.
    #[prop(into)]
    assurance: Signal<Assurance>,
    /// Whether the action destroys (a red button).
    #[prop(optional)]
    danger: bool,
    confirmed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let typed = RwSignal::new(String::new());
    // Each opening starts blank.
    Effect::new(move |_| {
        if open.get() {
            typed.set(String::new());
        }
    });
    let met = move || assurance.with(|assurance| typed.with(|typed| assurance.is_met_by(typed)));
    let field_id = StoredValue::new(format!("{id}-typed"));
    let run = move || {
        if met() {
            open.set(false);
            confirmed.run(());
        }
    };

    view! {
        <Dialog
            open
            id=id
            title=title
            lead=lead
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form
                class="modal-form"
                on:submit=move |event| {
                    event.prevent_default();
                    run();
                }
            >
                {move || match assurance.get() {
                    Assurance::Answer => None,
                    Assurance::Typed(expected) => {
                        let field_id = field_id.get_value();
                        Some(view! {
                            <div class="field">
                                <label for=field_id.clone()>
                                    {move || t_string!(i18n, admin.type_to_confirm)}
                                </label>
                                <p class="confirm-expected t-mono">{expected}</p>
                                <input
                                    id=field_id
                                    type="text"
                                    autocomplete="off"
                                    spellcheck="false"
                                    autofocus
                                    prop:value=move || typed.get()
                                    on:input=move |event| typed.set(event_target_value(&event))
                                />
                            </div>
                        })
                    }
                }}
                <footer class="modal-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, admin.cancel)}
                    </button>
                    <button class="btn" class:danger=danger type="submit" disabled=move || !met()>
                        {confirm}
                    </button>
                </footer>
            </form>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deletion_for_good_waits_for_the_exact_name() {
        let typed = Assurance::Typed("Le cache".to_owned());

        assert!(!typed.is_met_by(""));
        assert!(!typed.is_met_by("le cache"));
        assert!(typed.is_met_by(" Le cache "));
        assert!(Assurance::Answer.is_met_by(""));
    }
}
