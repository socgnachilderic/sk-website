//! Fields that suggest what the owner already knows while they invite: a
//! recruiter invited before, found by name, address or company, fills the
//! form; the company field suggests the companies met so far, and keeps
//! whatever is typed.

use leptos::prelude::*;

use crate::features::invitations::{RecruiterChoice, suggest_companies, suggest_recruiters};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Choice, Combobox, kept_results, search_text};

/// Whether `text` is long enough to search: two letters at least, as the
/// server asks.
fn worth_searching(text: &str) -> bool {
    text.trim().chars().count() >= 2
}

/// A recruiter as the list shows them, keyed by their address.
fn choice(recruiter: &RecruiterChoice) -> Choice {
    Choice {
        key: recruiter.email.clone(),
        label: recruiter.name(),
        detail: Some(recruiter.detail()),
        lead: None,
    }
}

/// Finds a recruiter invited before; picking one hands them to `fill`.
#[component]
pub(super) fn KnownRecruiter(
    /// What is typed in the field.
    query: RwSignal<String>,
    fill: Callback<RecruiterChoice>,
) -> impl IntoView {
    let i18n = use_i18n();
    let picked = RwSignal::new(None::<Choice>);
    let text = search_text(query, picked);
    let found = LocalResource::new(move || {
        let text = text.get();
        async move {
            match text {
                Some(text) if worth_searching(&text) => {
                    Some(suggest_recruiters(text).await.unwrap_or_default())
                }
                Some(_) => Some(Vec::new()),
                None => None,
            }
        }
    });
    // The last results stay while the next come, so the list never blinks.
    let shown = RwSignal::new(Vec::<RecruiterChoice>::new());
    Effect::new(move |_| {
        if let Some(Some(recruiters)) = found.get() {
            shown.set(recruiters);
        }
    });
    Effect::new(move |_| {
        let Some(chosen) = picked.get() else {
            return;
        };
        let recruiter = shown.with_untracked(|shown| {
            shown
                .iter()
                .find(|recruiter| recruiter.email == chosen.key)
                .cloned()
        });
        if let Some(recruiter) = recruiter {
            fill.run(recruiter);
        }
    });
    let nothing = Signal::derive(move || {
        if worth_searching(&query.get()) {
            t_string!(i18n, invitations.known_nothing).to_owned()
        } else {
            t_string!(i18n, invitations.type_more).to_owned()
        }
    });

    view! {
        <div class="field">
            <label for="invite-known">{move || t_string!(i18n, invitations.known_label)}</label>
            <Combobox
                id="invite-known"
                query
                choices=Signal::derive(move || shown.with(|shown| shown.iter().map(choice).collect()))
                searching=Signal::derive(move || found.get().is_none())
                picked
                icon=icondata_lu::LuUserSearch
                placeholder=Signal::derive(move || t_string!(i18n, invitations.known_placeholder).to_owned())
                nothing
                described_by="invite-known-hint"
            />
            <p class="hint" id="invite-known-hint">{move || t_string!(i18n, invitations.known_hint)}</p>
        </div>
    }
}

/// The company, typed freely, with the companies met so far suggested.
#[component]
pub(super) fn CompanyField(value: RwSignal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let picked = RwSignal::new(None::<Choice>);
    let text = search_text(value, picked);
    let found = LocalResource::new(move || {
        let text = text.get();
        async move {
            match text {
                Some(text) if worth_searching(&text) => {
                    let companies = suggest_companies(text).await.unwrap_or_default();
                    Some(
                        companies
                            .into_iter()
                            .map(|company| Choice {
                                key: company.clone(),
                                label: company,
                                detail: None,
                                lead: None,
                            })
                            .collect(),
                    )
                }
                Some(_) => Some(Vec::new()),
                None => None,
            }
        }
    });
    let (choices, searching) = kept_results(found);
    let nothing = Signal::derive(move || {
        if worth_searching(&value.get()) {
            t_string!(i18n, invitations.company_new).to_owned()
        } else {
            t_string!(i18n, invitations.type_more).to_owned()
        }
    });

    view! {
        <div class="field">
            <label for="invite-company">{move || t_string!(i18n, invitations.company)}</label>
            <Combobox
                id="invite-company"
                query=value
                choices
                searching
                picked
                icon=icondata_lu::LuBuilding2
                placeholder=Signal::derive(String::new)
                nothing
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::worth_searching;

    #[test]
    fn two_letters_are_needed_to_search() {
        assert!(!worth_searching(" a "));
        assert!(worth_searching("ac"));
        assert!(worth_searching("é1"));
    }
}
