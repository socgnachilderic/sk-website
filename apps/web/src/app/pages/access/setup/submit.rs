//! Sending the sheet: checked first where it can be, then sent; the button
//! turns while it is, the cursor goes to the field the site refused.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::focus::{control_of, field_of, focus};
use super::sheet::{Sheet, use_sheet};
use crate::app::routes::Page;
use crate::features::account::{AccessFailure, set_up_owner};
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::ArrowIcon;
use crate::shared::hydration::use_hydrated;

/// Tells what is wrong, and puts the cursor where it is.
fn refuse(sheet: &Sheet, failure: AccessFailure) {
    sheet.failure.set(Some(failure));
    if let Some(control) = control_of(failure) {
        focus(control);
    }
}

/// Sends the sheet, unless it can tell a field is missing; once the owner
/// exists, goes to their account.
pub(super) fn send(sheet: &Sheet, locale: Locale) {
    let sheet = *sheet;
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

/// The button, what it is about to do, and a failure about the sheet as a
/// whole rather than one of its fields.
#[component]
pub(super) fn SubmitRow() -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let hydrated = use_hydrated();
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
        } else {
            t_string!(i18n, setup.button)
        }
    };

    view! {
        <div class="setup-submit">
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
            <p class="setup-note">{move || t_string!(i18n, setup.note)}</p>
        </div>
        <p class="failure" role="alert">{general}</p>
    }
}
