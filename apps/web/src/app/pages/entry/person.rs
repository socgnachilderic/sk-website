use leptos::prelude::*;

use super::{Entry, EntryField, Form, Place, within};
use crate::features::clients::PersonEntry;
use crate::i18n::td_string;

/// A form holding someone to invite, at a place of its own.
pub(crate) trait HoldsPerson: Clone + Send + Sync + 'static {
    /// The person `at` this place, unless they were just removed.
    fn person(&mut self, at: usize) -> Option<&mut PersonEntry>;
}

impl HoldsPerson for PersonEntry {
    fn person(&mut self, _at: usize) -> Option<&mut PersonEntry> {
        Some(self)
    }
}

/// The first name, last name and address of someone to invite.
#[component]
pub(crate) fn PersonFields<F: HoldsPerson>(
    form: Form<F>,
    /// Starts the identifiers of the fields, unique in the page.
    #[prop(into)]
    id: String,
    /// Which person of the form, when it holds several.
    #[prop(optional)]
    at: usize,
) -> impl IntoView {
    let place = move |field: fn(&mut PersonEntry) -> &mut String| -> Place<F> {
        within(move |values: &mut F, _| values.person(at).map(field))
    };
    view! {
        <div class="two">
            <EntryField
                form
                id=format!("{id}-first-name")
                label=|locale| td_string!(locale, contact.first_name)
                place=place(|person| &mut person.first_name)
                required=true
            />
            <EntryField
                form
                id=format!("{id}-last-name")
                label=|locale| td_string!(locale, contact.last_name)
                place=place(|person| &mut person.last_name)
                required=true
            />
        </div>
        <EntryField
            form
            id=format!("{id}-email")
            label=|locale| td_string!(locale, contact.email)
            place=place(|person| &mut person.email)
            kind=Entry::Email
            required=true
        />
    }
}
