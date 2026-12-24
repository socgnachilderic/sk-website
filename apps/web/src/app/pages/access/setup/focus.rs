//! Where a failure is, and where the cursor goes for it.

#[cfg(feature = "hydrate")]
use leptos::prelude::{document, request_animation_frame};

use crate::features::account::{AccessFailure, SetupField};

/// The id of the control of `field`, where the cursor goes when it is wrong.
pub(super) fn input_id(field: SetupField) -> &'static str {
    match field {
        SetupField::FirstName => "first-name",
        SetupField::LastName => "last-name",
        SetupField::JobTitle => "job-title",
        SetupField::Birthdate => "birthdate",
        SetupField::Email => "email",
        SetupField::Phone => "phone",
        SetupField::Country => "country",
        SetupField::City => "city",
        SetupField::Password => "new-password",
    }
}

/// The field a failure is about, if it is about one.
pub(super) fn field_of(failure: AccessFailure) -> Option<SetupField> {
    match failure {
        AccessFailure::Invalid(field) => Some(field),
        AccessFailure::WeakPassword
        | AccessFailure::PasswordsDiffer
        | AccessFailure::ProviderAccountTaken => Some(SetupField::Password),
        _ => None,
    }
}

/// The step holding the field a failure is about.
pub(super) fn step_of(failure: AccessFailure) -> Option<usize> {
    field_of(failure).map(|field| match field {
        SetupField::FirstName
        | SetupField::LastName
        | SetupField::JobTitle
        | SetupField::Birthdate => 0,
        SetupField::Email | SetupField::Phone => 1,
        SetupField::Country | SetupField::City => 2,
        SetupField::Password => 3,
    })
}

/// The first control of each step, where the cursor goes when it opens.
pub(super) const FIRST_CONTROLS: [&str; super::STEPS] =
    ["first-name", "email", "country", "new-password"];

/// Where the cursor goes for a failure: the password typed again when the
/// two differ, else the control of the field it is about.
pub(super) fn control_of(failure: AccessFailure) -> Option<&'static str> {
    if failure == AccessFailure::PasswordsDiffer {
        Some("password-again")
    } else {
        field_of(failure).map(input_id)
    }
}

/// Puts the cursor in the control with this id.
pub(super) fn focus(id: &'static str) {
    #[cfg(feature = "hydrate")]
    request_animation_frame(move || {
        use wasm_bindgen::JsCast;

        if let Some(control) = document()
            .get_element_by_id(id)
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = control.focus();
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = id;
}
