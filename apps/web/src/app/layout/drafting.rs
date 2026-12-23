//! Drafting aids, for the curious: the D key lays the construction layer over
//! the page (its grid, and the boxes of the layout with the size of the one
//! under the pointer), and a readout follows the pointer with measurements.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use crate::i18n::{t_string, use_i18n};
use crate::shared::browser::{self, bounds};

/// The boxes the construction layer can measure.
const MEASURABLE: &str = "section, .copy, .contact-card, .btn, .link, h1, h2, h3, p, .chips, .figures, .log, .tools, .logo, .layout-container, .foot";

/// The readout that follows the pointer: drawing coordinates over the home
/// page's circuit, box sizes under the construction layer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Readout {
    text: RwSignal<String>,
    at: RwSignal<(f64, f64)>,
    shown: RwSignal<bool>,
    /// Ink on a dark ground, over the architect's view.
    dark: RwSignal<bool>,
    measuring: RwSignal<bool>,
}

impl Readout {
    pub(crate) fn show(self, text: String, pointer: (f64, f64), dark: bool) {
        self.text.set(text);
        self.at.set(pointer);
        self.dark.set(dark);
        self.shown.set(true);
    }

    pub(crate) fn hide(self) {
        self.shown.set(false);
    }

    /// Whether the construction layer is on: it owns the readout then.
    pub(crate) fn measuring(self) -> bool {
        self.measuring.get_untracked()
    }
}

/// The readout shared by the pages, provided by [`DraftingAids`].
pub(crate) fn use_readout() -> Readout {
    expect_context()
}

/// Outlines `element` as the box being measured, and no other.
fn mark_measured(element: Option<&Element>) {
    let previous = document().query_selector(".measured").ok().flatten();

    if previous.as_ref() == element {
        return;
    }

    if let Some(previous) = previous {
        _ = previous.class_list().remove_1("measured");
    }

    if let Some(element) = element {
        _ = element.class_list().add_1("measured");
    }
}

/// Provides the [`Readout`], then draws it and the construction layer's tag.
/// Must wrap the routes, so the pages find the readout.
#[component]
pub(crate) fn DraftingAids(children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let readout = Readout {
        text: RwSignal::new(String::new()),
        at: RwSignal::new((0.0, 0.0)),
        shown: RwSignal::new(false),
        dark: RwSignal::new(false),
        measuring: RwSignal::new(false),
    };
    provide_context(readout);

    let toggle = window_event_listener(leptos::ev::keydown, move |event| {
        let typing = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .is_some_and(|target| {
                target
                    .closest("input, textarea, select, [contenteditable]")
                    .ok()
                    .flatten()
                    .is_some()
            });

        if !event.key().eq_ignore_ascii_case("d")
            || event.meta_key()
            || event.ctrl_key()
            || event.alt_key()
            || typing
        {
            return;
        }

        let on = !readout.measuring.get_untracked();
        readout.measuring.set(on);
        browser::set_root_class("construct", on);

        if !on {
            mark_measured(None);
            readout.hide();
        }
    });

    let measure = window_event_listener(leptos::ev::pointermove, move |event| {
        if !readout.measuring.get_untracked() {
            return;
        }

        let element = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest(MEASURABLE).ok().flatten());
        mark_measured(element.as_ref());

        match element {
            Some(element) => {
                let (.., width, height) = bounds(&element);
                readout.show(
                    format!("{width:.0} × {height:.0}"),
                    (f64::from(event.client_x()), f64::from(event.client_y())),
                    false,
                );
            }
            None => readout.hide(),
        }
    });
    on_cleanup(move || {
        toggle.remove();
        measure.remove();
    });

    view! {
        {children()}
        <div
            class="coords"
            class:show=move || readout.shown.get()
            class:dark=move || readout.dark.get()
            style:transform=move || {
                let (x, y) = readout.at.get();
                format!("translate({:.0}px, {:.0}px)", x + 16.0, y + 16.0)
            }
            aria-hidden="true"
        >
            {move || readout.text.get()}
        </div>
        <span class="construct-tag" aria-live="polite">
            {move || readout.measuring.get().then(|| t_string!(i18n, drafting.construction_on))}
        </span>
    }
}
