//! The bill of parts of the drawing: each step of the sheet with what was
//! filled in, the one in hand pointed at, ticked once complete. It reads
//! the sheet back, so no step needs a summary of its own.

use leptos::prelude::*;

use super::STEPS;
use super::sheet::{Sheet, use_sheet};
use super::stepper::TITLES;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Choice;

/// What `step` of the sheet holds, in a few words; empty while nothing is.
fn read_back(sheet: &Sheet, step: usize) -> String {
    let label = |choice: RwSignal<Option<Choice>>| {
        choice.with(|choice| choice.as_ref().map(|choice| choice.label.clone()))
    };

    let parts: Vec<String> = match step {
        0 => vec![sheet.first_name.get(), sheet.last_name.get()],
        1 => vec![
            sheet.email.get(),
            match (label(sheet.dial), sheet.phone.get()) {
                (Some(dial), phone) if !phone.trim().is_empty() => format!("{dial} {phone}"),
                _ => String::new(),
            },
        ],
        2 => vec![
            label(sheet.city).unwrap_or_default(),
            label(sheet.country).unwrap_or_default(),
        ],
        _ => vec![if sheet.password.with(String::is_empty) {
            String::new()
        } else {
            "••••••••".to_owned()
        }],
    };

    let separator = if step == 0 { " " } else { ", " };
    parts
        .into_iter()
        .map(|part| part.trim().to_owned())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(separator)
}

#[component]
pub(super) fn BillOfParts(done: Signal<[bool; STEPS]>) -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let row = move |index: usize| {
        let complete = move || done.get()[index];
        let value = move || {
            let read = read_back(&sheet, index);

            if read.is_empty() {
                t_string!(i18n, setup.blank).to_owned()
            } else {
                read
            }
        };
        view! {
            <tr class:done=complete class:current=move || sheet.step.get() == index>
                <td>{format!("{:02}", index + 1)}</td>
                <td>
                    <span class="bill-part">{move || TITLES[index](i18n.get_locale())}</span>
                    <span class="bill-value">{value}</span>
                </td>
                <td>
                    {move || {
                        if complete() {
                            t_string!(i18n, setup.part_done)
                        } else {
                            t_string!(i18n, setup.part_todo)
                        }
                    }}
                </td>
            </tr>
        }
    };

    view! {
        <table class="bill">
            <caption>{move || t_string!(i18n, setup.bill)}</caption>
            <tbody>{(0..STEPS).map(row).collect_view()}</tbody>
        </table>
    }
}
