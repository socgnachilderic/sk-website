//! The bill of parts of the drawing: the four groups of the sheet, ticked as
//! they are completed.

use leptos::prelude::*;

use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// The bill of parts of the drawing: the four groups of the sheet, ticked as
/// they are completed.
#[component]
pub(super) fn BillOfParts(done: Signal<[bool; 4]>) -> impl IntoView {
    let i18n = use_i18n();
    let parts: [fn(Locale) -> &'static str; 4] = [
        |l| td_string!(l, setup.groups.you),
        |l| td_string!(l, setup.groups.contact),
        |l| td_string!(l, setup.groups.place),
        |l| td_string!(l, setup.groups.access),
    ];
    view! {
        <table class="bill">
            <caption>{move || t_string!(i18n, setup.bill)}</caption>
            <tbody>
                {parts
                    .into_iter()
                    .enumerate()
                    .map(|(index, name)| {
                        let complete = move || done.get()[index];
                        view! {
                            <tr class:done=complete>
                                <td>{format!("{:02}", index + 1)}</td>
                                <td>{move || name(i18n.get_locale())}</td>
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
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}
