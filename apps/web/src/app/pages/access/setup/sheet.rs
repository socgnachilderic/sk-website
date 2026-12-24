//! What the sheet holds while it is filled in, and what it can tell about
//! itself: which groups are complete, which field is missing.

use leptos::prelude::*;

use super::super::Progress;
use super::choices::dial_choice;
use super::focus::field_of;
use super::{DEFAULT_REGION, MIN_PASSWORD, STEPS};
use crate::features::account::{AccessFailure, OwnerSetup, PhoneShape, SetupField};
use crate::shared::components::Choice;
use crate::shared::i18n::Date;

/// What the sheet holds while it is filled in.
#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub(super) first_name: RwSignal<String>,
    pub(super) last_name: RwSignal<String>,
    pub(super) job_title: RwSignal<String>,
    pub(super) birthdate: RwSignal<Option<Date>>,
    pub(super) email: RwSignal<String>,
    pub(super) dial: RwSignal<Option<Choice>>,
    pub(super) dial_query: RwSignal<String>,
    /// Whether the dial code was picked by hand, rather than following the
    /// country.
    pub(super) dial_chosen: RwSignal<bool>,
    pub(super) phone: RwSignal<String>,
    pub(super) phone_shape: RwSignal<PhoneShape>,
    pub(super) country: RwSignal<Option<Choice>>,
    pub(super) country_query: RwSignal<String>,
    pub(super) city: RwSignal<Option<Choice>>,
    pub(super) city_query: RwSignal<String>,
    pub(super) password: RwSignal<String>,
    pub(super) again: RwSignal<String>,
    /// The step on screen, from 0, and the furthest one reached.
    pub(super) step: RwSignal<usize>,
    pub(super) reached: RwSignal<usize>,
    /// Whether the last move between steps went forward.
    pub(super) forward: RwSignal<bool>,
    pub(super) failure: RwSignal<Option<AccessFailure>>,
    pub(super) pending: RwSignal<bool>,
    pub(super) granted: RwSignal<bool>,
}

/// The sheet of the board, which every group of the form fills in.
pub(super) fn use_sheet() -> Sheet {
    expect_context()
}

impl Sheet {
    pub(super) fn new() -> Self {
        let (code, dial_code, flag) = DEFAULT_REGION;
        let dial = dial_choice(code, dial_code, flag, None);
        Self {
            first_name: RwSignal::new(String::new()),
            last_name: RwSignal::new(String::new()),
            job_title: RwSignal::new(String::new()),
            birthdate: RwSignal::new(None),
            email: RwSignal::new(String::new()),
            dial_query: RwSignal::new(String::new()),
            dial: RwSignal::new(Some(dial)),
            dial_chosen: RwSignal::new(false),
            phone: RwSignal::new(String::new()),
            phone_shape: RwSignal::new(PhoneShape::default()),
            country: RwSignal::new(None),
            country_query: RwSignal::new(String::new()),
            city: RwSignal::new(None),
            city_query: RwSignal::new(String::new()),
            password: RwSignal::new(String::new()),
            again: RwSignal::new(String::new()),
            step: RwSignal::new(0),
            reached: RwSignal::new(0),
            forward: RwSignal::new(true),
            failure: RwSignal::new(None),
            pending: RwSignal::new(false),
            granted: RwSignal::new(false),
        }
    }

    /// Whether `field` is the one the last attempt found wrong.
    pub(super) fn wrong(self, field: SetupField) -> Signal<bool> {
        Signal::derive(move || {
            self.failure
                .get()
                .is_some_and(|failure| field_of(failure) == Some(field))
        })
    }

    /// Forgets the failure of `field` once it is being corrected.
    pub(super) fn corrected(self, field: SetupField) {
        if self.wrong(field).get_untracked() {
            self.failure.set(None);
        }
    }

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

    /// Which of the four groups are complete: you, reaching you, where,
    /// access.
    pub(super) fn groups(self) -> [bool; STEPS] {
        let filled = |value: RwSignal<String>| value.with(|value| !value.trim().is_empty());
        [
            filled(self.first_name)
                && filled(self.last_name)
                && filled(self.job_title)
                && self.birthdate.with(Option::is_some),
            self.email.with(|email| email.contains('@'))
                && self.phone_shape.with(|shape| shape.valid),
            self.country.with(Option::is_some) && self.city.with(Option::is_some),
            self.password
                .with(|password| password.chars().count() >= MIN_PASSWORD)
                && self.password.get() == self.again.get(),
        ]
    }

    /// The first field of `step` the sheet can tell is wrong before
    /// sending it.
    pub(super) fn gap_in(self, step: usize) -> Option<AccessFailure> {
        let blank = |value: RwSignal<String>| value.with(|value| value.trim().is_empty());
        let invalid = |field| Some(AccessFailure::Invalid(field));

        match step {
            0 if blank(self.first_name) => invalid(SetupField::FirstName),
            0 if blank(self.last_name) => invalid(SetupField::LastName),
            0 if blank(self.job_title) => invalid(SetupField::JobTitle),
            0 if self.birthdate.with(Option::is_none) => invalid(SetupField::Birthdate),
            1 if !self.email.with(|email| email.contains('@')) => invalid(SetupField::Email),
            1 if !self.phone_shape.with(|shape| shape.valid) => invalid(SetupField::Phone),
            2 if self.country.with(Option::is_none) => invalid(SetupField::Country),
            2 if self.city.with(Option::is_none) => invalid(SetupField::City),
            3 if self
                .password
                .with(|password| password.chars().count() < MIN_PASSWORD) =>
            {
                Some(AccessFailure::WeakPassword)
            }
            3 if self.password.get() != self.again.get() => Some(AccessFailure::PasswordsDiffer),
            _ => None,
        }
    }

    /// The first field of the whole sheet it can tell is wrong.
    pub(super) fn first_gap(self) -> Option<AccessFailure> {
        (0..STEPS).find_map(|step| self.gap_in(step))
    }

    /// Shows `step`, reached from the one on screen.
    pub(super) fn go_to(self, step: usize) {
        let from = self.step.get_untracked();

        if step == from {
            return;
        }

        self.forward.set(step > from);
        self.step.set(step);
        self.reached
            .update(|reached| *reached = (*reached).max(step));
    }

    pub(super) fn setup(self) -> OwnerSetup {
        let key = |choice: RwSignal<Option<Choice>>| {
            choice.with(|choice| {
                choice
                    .as_ref()
                    .map(|choice| choice.key.clone())
                    .unwrap_or_default()
            })
        };
        OwnerSetup {
            first_name: self.first_name.get(),
            last_name: self.last_name.get(),
            job_title: self.job_title.get(),
            birthdate: self.birthdate.get().map(Date::iso).unwrap_or_default(),
            email: self.email.get(),
            phone_region: key(self.dial),
            phone: self.phone.get(),
            country: key(self.country),
            city: key(self.city).parse().unwrap_or_default(),
            password: self.password.get(),
        }
    }
}
