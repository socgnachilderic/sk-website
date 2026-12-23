//! Leaving a page holding changes not saved yet: the browser asks before
//! closing or reloading it, and a link of the site opens a confirmation
//! first, so a tab or a breadcrumb never throws the changes away unasked.

use leptos::prelude::*;
use leptos_router::NavigateOptions;

use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Assurance, ConfirmDialog};
use crate::shared::navigation::use_navigator;

/// Guards the page while `changed` holds. Call it in a component's body and
/// draw `LeaveConfirm` with what it returns.
#[derive(Clone, Copy)]
pub(crate) struct LeaveGuard {
    asking: RwSignal<bool>,
    /// The address the owner asked to go to.
    destination: RwSignal<Option<String>>,
}

impl LeaveGuard {
    pub(crate) fn new(changed: Signal<bool>) -> Self {
        let guard = Self {
            asking: RwSignal::new(false),
            destination: RwSignal::new(None),
        };
        imp::watch(guard, changed);
        guard
    }
}

/// The confirmation a guarded link opens: stay, or go without saving.
#[component]
pub(crate) fn LeaveConfirm(guard: LeaveGuard) -> impl IntoView {
    let i18n = use_i18n();
    let navigator = use_navigator();
    let leave = Callback::new(move |()| {
        if let Some(destination) = guard.destination.get_untracked() {
            navigator.go(&destination, NavigateOptions::default());
        }
    });
    view! {
        <ConfirmDialog
            open=guard.asking
            id="leave-dialog"
            title=Signal::derive(move || t_string!(i18n, admin.leave_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, admin.leave_body).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, admin.leave_confirm).to_owned())
            assurance=Signal::derive(|| Assurance::Answer)
            danger=true
            confirmed=leave
        />
    }
}

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::ev;
    use leptos::prelude::*;
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::{Element, MouseEvent};
    use leptos_use::{UseEventListenerOptions, use_document, use_event_listener_with_options};

    use super::LeaveGuard;

    pub(super) fn watch(guard: LeaveGuard, changed: Signal<bool>) {
        let unload = window_event_listener(ev::beforeunload, move |event| {
            if changed.get_untracked() {
                event.prevent_default();
            }
        });
        on_cleanup(move || unload.remove());
        // Caught on its way down, before the router follows the link.
        let _ = use_event_listener_with_options(
            use_document(),
            ev::click,
            move |event: MouseEvent| {
                if !changed.get_untracked() {
                    return;
                }

                if let Some(destination) = followed(&event) {
                    event.prevent_default();
                    event.stop_propagation();
                    guard.destination.set(Some(destination));
                    guard.asking.set(true);
                }
            },
            UseEventListenerOptions::default().capture(true),
        );
    }

    /// The page of the site a plain click on a link leads to, when it is
    /// not the one open.
    fn followed(event: &MouseEvent) -> Option<String> {
        if event.default_prevented()
            || event.button() != 0
            || event.ctrl_key()
            || event.meta_key()
            || event.shift_key()
            || event.alt_key()
        {
            return None;
        }

        let link = event
            .target()?
            .dyn_into::<Element>()
            .ok()?
            .closest("a[href]")
            .ok()??;

        if link.has_attribute("download")
            || link
                .get_attribute("target")
                .is_some_and(|target| target != "_self")
        {
            return None;
        }

        let href = link.get_attribute("href")?;
        let location = window().location();
        let origin = location.origin().ok()?;
        let path = href.strip_prefix(&origin).unwrap_or(&href);

        if !path.starts_with('/') || path.starts_with("//") {
            return None;
        }

        let here = format!("{}{}", location.pathname().ok()?, location.search().ok()?);
        (path != here).then(|| path.to_owned())
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    use leptos::prelude::*;

    use super::LeaveGuard;

    /// Nothing to guard before the page is live.
    pub(super) fn watch(_guard: LeaveGuard, _changed: Signal<bool>) {}
}
