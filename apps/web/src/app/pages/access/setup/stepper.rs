//! The steps of the sheet in a row, as drafting balloons strung on a line
//! that inks as they are completed. A step done, or reached, can be gone
//! back to; one ahead only by completing those before it.

use icondata_lu::LuCheck;
use leptos::prelude::*;
use leptos_icons::Icon;

use super::STEPS;
use super::focus::{FIRST_CONTROLS, focus};
use super::sheet::use_sheet;
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// The title of each step.
pub(super) const TITLES: [fn(Locale) -> &'static str; STEPS] = [
    |l| td_string!(l, setup.groups.you),
    |l| td_string!(l, setup.groups.contact),
    |l| td_string!(l, setup.groups.place),
    |l| td_string!(l, setup.groups.access),
];

#[component]
pub(super) fn Stepper(done: Signal<[bool; STEPS]>) -> impl IntoView {
    let sheet = use_sheet();
    let i18n = use_i18n();
    let step = move |index: usize| {
        let title = TITLES[index];
        let complete = move || done.get()[index];
        let current = move || sheet.step.get() == index;
        view! {
            <li class="stepper-step" class:done=complete class:current=current>
                <button
                    type="button"
                    aria-current=move || current().then_some("step")
                    disabled=move || { index > sheet.reached.get() || sheet.pending.get() }
                    on:click=move |_| {
                        sheet.failure.set(None);
                        sheet.go_to(index);
                        focus(FIRST_CONTROLS[index]);
                    }
                >
                    <span class="stepper-balloon" aria-hidden="true">
                        <span class="stepper-number">{format!("{:02}", index + 1)}</span>
                        <span class="stepper-tick">
                            <Icon icon=LuCheck />
                        </span>
                    </span>
                    <span class="stepper-title">{move || title(i18n.get_locale())}</span>
                </button>
            </li>
        }
    };

    view! {
        <nav class="stepper" aria-label=move || t_string!(i18n, setup.steps)>
            <ol>{(0..STEPS).map(step).collect_view()}</ol>
            <p class="stepper-count" aria-hidden="true">
                {move || {
                    td_string!(
                        i18n.get_locale(), setup.step_of, step = sheet.step.get() + 1, total = STEPS
                    )
                }}
            </p>
        </nav>
    }
}
