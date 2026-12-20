//! What the invitations page keeps while the owner works on it: its state
//! in the address, the rows ticked and the invitation opened.

use leptos::prelude::*;

use crate::app::pages::lists::{ListAddress, Selection};
use crate::features::invitations::INVITATION_LIST;

#[derive(Debug, Clone, Copy)]
pub(super) struct TableState {
    pub(super) address: ListAddress,
    /// The invitations ticked, among those still running.
    pub(super) selection: Selection,
    pub(super) open: RwSignal<Option<String>>,
}

impl TableState {
    pub(super) fn new() -> Self {
        Self {
            address: ListAddress::new(INVITATION_LIST),
            selection: Selection::new(),
            open: RwSignal::new(None),
        }
    }
}
