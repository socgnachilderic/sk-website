//! What the form and the drawing share while a sign-in goes on.

use std::time::Duration;

use leptos::html::Input;
use leptos::prelude::*;

use super::super::Progress;
use super::super::sequence::Trace;
use super::method::Method;
use crate::app::routes::Page;
use crate::features::account::AccessFailure;
use crate::i18n::Locale;
use crate::shared::browser;
use crate::shared::error::AppError;

/// What the form and the drawing share.
#[derive(Debug, Clone, Copy)]
pub(super) struct SignIn {
    pub(super) method: RwSignal<Method>,
    pub(super) pending: RwSignal<bool>,
    pub(super) failure: RwSignal<Option<AccessFailure>>,
    pub(super) granted: RwSignal<bool>,
    pub(super) code_sent: RwSignal<bool>,
    pub(super) identifier: RwSignal<String>,
    /// The page of the workshop the owner came for, from an email.
    pub(super) next: StoredValue<Option<String>>,
}

impl SignIn {
    pub(super) fn progress(self) -> Progress {
        if self.granted.get() {
            Progress::Granted
        } else if self.pending.get() {
            Progress::Asking
        } else if self.failure.get().is_some() {
            Progress::Refused
        } else {
            Progress::Idle
        }
    }

    pub(super) fn trace(self) -> Trace {
        let method = self.method.get();
        Trace::of(
            method,
            self.progress(),
            !self.identifier.get().trim().is_empty(),
            method == Method::Code && self.code_sent.get(),
        )
    }

    pub(super) fn start(self) {
        self.pending.set(true);
        self.failure.set(None);
    }

    /// Ends a sign-in: the last arrow is drawn, then this page loads
    /// again in full: the server, which knows the new session, leads to the
    /// workshop or to the account. Or the reason it failed.
    pub(super) fn finish(self, result: Result<(), AccessFailure>, locale: Locale) {
        self.pending.set(false);

        match result {
            Ok(()) => {
                self.granted.set(true);

                let signed_in = match self.next.get_value() {
                    Some(next) => format!("{}?next={next}", Page::SignIn.path(locale)),
                    None => Page::SignIn.path(locale),
                };

                set_timeout(
                    move || browser::go_to(&signed_in),
                    Duration::from_millis(650),
                );
            }
            Err(error) => self.failure.set(Some(error)),
        }
    }
}

/// The value typed in an input, empty before hydration.
pub(in crate::app::pages::access) fn value(input: NodeRef<Input>) -> String {
    input
        .get_untracked()
        .map(|input| input.value())
        .unwrap_or_default()
}

/// A server function's answer, its transport failure counted as unexpected.
pub(in crate::app::pages::access) fn flatten(
    result: Result<Result<(), AccessFailure>, AppError>,
) -> Result<(), AccessFailure> {
    result.unwrap_or(Err(AccessFailure::Unexpected))
}
