//! Moving to another page from code: the router's `use_navigate`, held in
//! the browser only.
//!
//! On the server, the router's navigate function and any value kept in
//! local storage sit in a `SendWrapper`, which panics when it is dropped on
//! another thread than the one that made it: a page whose owner ends on
//! another worker of the runtime (a `Transition` resolved elsewhere) took
//! the request down with it. A page only navigates in the browser, so the
//! server build holds nothing.

use leptos_router::NavigateOptions;

/// Leads to another page, once the page is live in the browser.
#[derive(Clone, Copy)]
pub(crate) struct Navigator(imp::Held);

impl Navigator {
    /// Goes to `path`; does nothing before the page is live.
    pub(crate) fn go(self, path: &str, options: NavigateOptions) {
        imp::go(self.0, path, options);
    }
}

/// The navigator of the current page. Call it where a hook may be called:
/// in a component's body.
pub(crate) fn use_navigator() -> Navigator {
    Navigator(imp::held())
}

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::prelude::*;
    use leptos_router::NavigateOptions;
    use leptos_router::hooks::use_navigate;

    type Navigate = Box<dyn Fn(&str, NavigateOptions)>;

    pub(super) type Held = StoredValue<Navigate, LocalStorage>;

    pub(super) fn held() -> Held {
        StoredValue::new_local(Box::new(use_navigate()) as Navigate)
    }

    pub(super) fn go(held: Held, path: &str, options: NavigateOptions) {
        held.with_value(|navigate| navigate(path, options));
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    use leptos_router::NavigateOptions;

    /// Nothing to hold outside the browser.
    #[derive(Clone, Copy)]
    pub(super) struct Held;

    pub(super) fn held() -> Held {
        Held
    }

    pub(super) fn go(_held: Held, _path: &str, _options: NavigateOptions) {}
}
