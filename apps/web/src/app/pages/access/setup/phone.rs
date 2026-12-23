//! The phone: its dial code, then the number, laid out the way that country
//! writes numbers once typing pauses, and ticked once it can be dialled.

use icondata_lu::LuCheck;
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_use::signal_debounced;

use super::DEBOUNCE_MS;
use super::dial::DialPicker;
use super::sheet::use_sheet;
use crate::features::account::{SetupField, shape_phone};

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// Lays the number out as its country writes it, whenever the site answers
/// for the number still in the field: never under a key being typed.
fn lay_out() {
    let sheet = use_sheet();
    let typed: Signal<String> = signal_debounced(sheet.phone, DEBOUNCE_MS);
    let shape = LocalResource::new(move || {
        let region = sheet
            .dial
            .with(|dial| dial.as_ref().map(|dial| dial.key.clone()))
            .unwrap_or_default();
        let typed = typed.get();
        async move { shape_phone(region, typed).await.ok() }
    });
    Effect::new(move |_| {
        let Some(Some(shape)) = shape.get() else {
            return;
        };

        let current = sheet.phone.get_untracked();

        if digits(&shape.shown) == digits(&current) {
            if !shape.shown.is_empty() && shape.shown != current {
                sheet.phone.set(shape.shown.clone());
            }

            sheet.phone_shape.set(shape);
        } else {
            sheet
                .phone_shape
                .update(|known| known.example.clone_from(&shape.example));
        }
    });
}

#[component]
pub(super) fn PhoneField() -> impl IntoView {
    let sheet = use_sheet();
    lay_out();
    let wrong = sheet.wrong(SetupField::Phone);
    let valid = move || sheet.phone_shape.with(|shape| shape.valid);
    let example = move || {
        sheet
            .phone_shape
            .with(|shape| shape.example.clone())
            .unwrap_or_default()
    };

    view! {
        <div class="phone-field" class:valid=valid>
            <DialPicker />
            <input
                id="phone"
                name="phone"
                type="tel"
                inputmode="tel"
                autocomplete="tel-national"
                aria-invalid=move || wrong.get().then_some("true")
                aria-describedby="phone-problem"
                placeholder=example
                prop:value=move || sheet.phone.get()
                on:input=move |event| {
                    sheet.phone.set(event_target_value(&event));
                    sheet.phone_shape.update(|shape| shape.valid = false);
                    sheet.corrected(SetupField::Phone);
                }
            />
            <span class="phone-check" aria-hidden="true">
                <Icon icon=LuCheck />
            </span>
        </div>
    }
}
