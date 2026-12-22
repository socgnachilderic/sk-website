//! What the list of presentations keeps while the owner works on it: its
//! state in the address, the rows ticked, and those moved away. It outlives
//! a reload of the list.

use leptos::prelude::*;

use crate::app::pages::lists::{ListAddress, Selection};
use crate::features::presentations::PRESENTATION_LIST;

#[derive(Debug, Clone, Copy)]
pub(super) struct ListState {
    pub(super) address: ListAddress,
    pub(super) selection: Selection,
    /// Presentations moved away, until the list is read again.
    pub(super) hidden: RwSignal<Vec<String>>,
}

impl ListState {
    pub(super) fn new() -> Self {
        Self {
            address: ListAddress::new(PRESENTATION_LIST),
            selection: Selection::new(),
            hidden: RwSignal::new(Vec::new()),
        }
    }
}
