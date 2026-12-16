//! Going through the sheet: each step is checked before the next opens; the
//! last one sends it. The button turns while it is sent, and a refusal opens
//! the step at fault with the cursor in the field.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::STEPS;
use super::focus::{FIRST_CONTROLS, control_of, field_of, focus, step_of};
use super::sheet::{Sheet, use_sheet};
use crate::app::routes::Page;
use crate::features::account::{AccessFailure, set_up_owner};
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::ArrowIcon;
use crate::shared::hydration::use_hydrated;

/// Tells what is wrong, on the step it is about, the cursor in its field.
fn refuse(sheet: &Sheet, failure: AccessFailure) {
    sheet.failure.set(Some(failure));
    if let Some(step) = step_of(failure) {
        sheet.go_to(step);
    }
    if let Some(control) = control_of(failure) {
        focus(control);
    }
}

/// Opens the next step once this one is complete, or sends the sheet from
/// the last; once the owner exists, goes to their account.
pub(super) fn advance(sheet: &Sheet, locale: Locale) {
    let sheet = *sheet;
    let step = sheet.step.get_untracked();
    if step + 1 < STEPS {
        if let Some(gap) = sheet.gap_in(step) {
            refuse(&sheet, gap);
        } else {
            sheet.failure.set(None);
            sheet.go_to(step + 1);
            focus(FIRST_CONTROLS[step + 1]);
        }
        return;
    }
    if let Some(gap) = sheet.first_gap() {
        refuse(&sheet, gap);
        return;
    }
    let setup = sheet.setup();
    sheet.pending.set(true);
    sheet.failure.set(None);
    spawn_local(async move {
        let answer = set_up_owner(setup, locale.code().to_owned())
            .await
            .unwrap_or(Err(AccessFailure::Unexpected));
        sheet.pending.set(false);
        match answer {
            Ok(()) => {
                sheet.granted.set(true);
                let account = Page::Account.path(locale);
                set_timeout(move || browser::go_to(account), Duration::from_millis(900));
            }
            Err(failure) => refuse(&sheet, failure),
        }
    });
}

/// Back, then on: continue, or create the account on the last step; and a
/// failure about the sheet as a whole rather than one of its fields.
#[component]
pub(super) fn StepNav() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let last = move || sheet.step.get() + 1 == STEPS;
    let general = move || {
        sheet
            .failure
            .get()
            .filter(|failure| field_of(*failure).is_none())
            .map(|failure| failure.message(i18n.get_locale()))
    };
    let label = move || {
        if sheet.granted.get() {
            t_string!(i18n, sign_in.granted)
        } else if sheet.pending.get() {
            t_string!(i18n, setup.busy)
        } else if last() {
            t_string!(i18n, setup.button)
        } else {
            t_string!(i18n, setup.next)
        }
    };
    let back = move |_| {
        let step = sheet.step.get_untracked();
        if step > 0 {
            sheet.failure.set(None);
            sheet.go_to(step - 1);
            focus(FIRST_CONTROLS[step - 1]);
        }
    };

    view! {
        <p class="failure" role="alert">{general}</p>
        <div class="setup-nav">
            <button
                type="button"
                class="btn btn-ghost"
                class:gone=move || sheet.step.get() == 0
                on:click=back
            >
                {move || t_string!(i18n, setup.back)}
            </button>
            <p class="setup-note" class:gone=move || !last()>{move || t_string!(i18n, setup.note)}</p>
            <button
                class="btn"
                type="submit"
                class:loading=move || sheet.pending.get()
                disabled=move || !hydrated.get()
            >
                <span class="spinner" aria-hidden="true"></span>
                <span>{label}</span>
                <ArrowIcon />
            </button>
        </div>
    }
}
