//! Group 04, access: the password, shown on demand and weighed while it is
//! typed, then typed again.

use icondata_lu::{LuCheck, LuEye, LuEyeOff, LuKeyRound};
use leptos::prelude::*;
use leptos_icons::Icon;

use super::MIN_PASSWORD;
use super::field::Field;
use super::group::Group;
use super::sheet::use_sheet;
use crate::features::account::SetupField;
use crate::i18n::{t_string, td_string, use_i18n};

/// How strong a password looks, from 0 to 4: long enough, longer, mixed
/// case, and digits or signs.
fn strength(password: &str) -> usize {
    let length = password.chars().count();
    [
        length >= MIN_PASSWORD,
        length >= 16,
        password.chars().any(char::is_lowercase) && password.chars().any(char::is_uppercase),
        password
            .chars()
            .any(|c| c.is_ascii_digit() || !c.is_alphanumeric()),
    ]
    .iter()
    .filter(|met| **met)
    .count()
}

#[component]
pub(super) fn PasswordGroup(done: Signal<bool>) -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let shown = RwSignal::new(false);
    let kind = move || if shown.get() { "text" } else { "password" };
    let score = move || sheet.password.with(|password| strength(password));
    let verdict = move || {
        let locale = i18n.get_locale();
        if sheet.password.with(String::is_empty) {
            return td_string!(locale, setup.strength.empty);
        }
        match score() {
            0 | 1 => td_string!(locale, setup.strength.weak),
            2 | 3 => td_string!(locale, setup.strength.fair),
            _ => td_string!(locale, setup.strength.strong),
        }
    };
    let matches =
        move || !sheet.again.with(String::is_empty) && sheet.password.get() == sheet.again.get();
    let wrong = sheet.wrong(SetupField::Password);

    view! {
        <Group
            number="04"
            title=|l| td_string!(l, setup.groups.access)
            hint=|l| td_string!(l, setup.groups.access_hint)
            done
        >
            <Field id="new-password" label=|l| td_string!(l, setup.password) field=SetupField::Password wide=true>
                <span class="setup-input">
                    <span class="setup-input-icon" aria-hidden="true">
                        <Icon icon=LuKeyRound />
                    </span>
                    <input
                        id="new-password"
                        name="new-password"
                        type=kind
                        autocomplete="new-password"
                        aria-invalid=move || wrong.get().then_some("true")
                        aria-describedby="new-password-problem new-password-strength"
                        prop:value=move || sheet.password.get()
                        on:input=move |event| {
                            sheet.password.set(event_target_value(&event));
                            sheet.corrected(SetupField::Password);
                        }
                    />
                    <button
                        type="button"
                        class="setup-reveal"
                        aria-pressed=move || shown.get().to_string()
                        aria-label=move || {
                            if shown.get() {
                                t_string!(i18n, sign_in.hide_password)
                            } else {
                                t_string!(i18n, sign_in.show_password)
                            }
                        }
                        on:click=move |_| shown.update(|shown| *shown = !*shown)
                    >
                        <Icon icon=Signal::derive(move || if shown.get() { LuEyeOff } else { LuEye }) />
                    </button>
                </span>
                <div class="strength" id="new-password-strength" data-score=score>
                    <span class="strength-bars" aria-hidden="true">
                        <i></i>
                        <i></i>
                        <i></i>
                        <i></i>
                    </span>
                    <span class="strength-word">{verdict}</span>
                </div>
            </Field>
            <Field id="password-again" label=|l| td_string!(l, setup.password_again) field=SetupField::Password wide=true>
                <span class="setup-input" class:matches=matches>
                    <span class="setup-input-icon" aria-hidden="true">
                        <Icon icon=LuKeyRound />
                    </span>
                    <input
                        id="password-again"
                        name="password-again"
                        type=kind
                        autocomplete="new-password"
                        prop:value=move || sheet.again.get()
                        on:input=move |event| {
                            sheet.again.set(event_target_value(&event));
                            sheet.corrected(SetupField::Password);
                        }
                    />
                    <span class="setup-match" aria-hidden="true">
                        <Icon icon=LuCheck />
                    </span>
                </span>
            </Field>
            <p class="setup-hint">{move || t_string!(i18n, setup.password_hint)}</p>
        </Group>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_is_stronger_longer_and_mixed() {
        assert_eq!(strength("short"), 0);
        assert_eq!(strength("correct horse"), 2);
        assert_eq!(strength("Correct horse battery 9"), 4);
    }
}
