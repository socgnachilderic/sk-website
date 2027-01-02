//! What the pages managing a list of entries share (quotes, books,
//! publications, the résumé's catalogue): a table whose rows are edited in
//! a side panel, moved and removed, over the [`Managed`] thing they list.

mod form;
mod panel;
mod person;
mod table;

use std::future::Future;

use leptos::prelude::*;

pub(crate) use self::form::{
    Entry, EntryChoice, EntryField, Form, LanguageSwitch, Place, at, within,
};
pub(crate) use self::panel::{EntryPanel, incomplete};
pub(crate) use self::person::{HoldsPerson, PersonFields};
pub(crate) use self::table::{EntrySection, EntryTable};
use crate::features::library::Way;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// Something the owner manages in a list.
pub(crate) trait Managed: Clone + Send + Sync + 'static {
    /// Its identifier; `None` until it is saved.
    fn id(&self) -> Option<&str>;

    /// Its name, as the owner reads it in `locale`.
    fn name(&self, locale: Locale) -> String;

    /// The panel's title, for a new one or a known one.
    fn heading(&self, locale: Locale) -> &'static str;

    /// The first language whose text lacks something required.
    fn missing(&self) -> Option<Locale>;

    fn save(self) -> impl Future<Output = Result<(), AppError>>;

    fn remove(id: String) -> impl Future<Output = Result<(), AppError>>;

    /// Moves it by one place; an unordered list never asks.
    fn shift(_id: String, _way: Way) -> impl Future<Output = Result<(), AppError>> {
        std::future::ready(Ok(()))
    }
}

/// Which entry of a list is being edited or removed, page-wide: the rows
/// come and go under a `Transition`.
#[derive(Debug)]
pub(crate) struct Entries<T: Send + Sync + 'static> {
    editing: RwSignal<Option<T>>,
    open: RwSignal<bool>,
    removing: RwSignal<Option<T>>,
    asking: RwSignal<bool>,
    /// Called once the list has changed.
    changed: Callback<()>,
}

impl<T: Send + Sync + 'static> Clone for Entries<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Entries<T> {}

impl<T: Managed> Entries<T> {
    pub(crate) fn new(changed: Callback<()>) -> Self {
        Self {
            editing: RwSignal::new(None),
            open: RwSignal::new(false),
            removing: RwSignal::new(None),
            asking: RwSignal::new(false),
            changed,
        }
    }

    /// Opens the panel on an entry, blank for a new one.
    pub(crate) fn edit(self, entry: T) {
        self.editing.set(Some(entry));
        self.open.set(true);
    }

    /// Asks before removing one.
    fn ask(self, entry: T) {
        self.removing.set(Some(entry));
        self.asking.set(true);
    }
}
