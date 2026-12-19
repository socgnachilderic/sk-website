//! What the invitations page keeps while the owner works on it: the
//! filter, which invitations it shows and the one opened.

use leptos::prelude::*;

use crate::features::invitations::InvitationView;

/// Which invitations the table shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    /// Those whose access still lasts.
    Live,
    /// Those over or withdrawn.
    Ended,
    All,
}

impl Shown {
    pub(super) const ALL: [Self; 3] = [Self::Live, Self::Ended, Self::All];

    pub(super) fn keeps(self, invitation: &InvitationView) -> bool {
        match self {
            Self::Live => invitation.is_live(),
            Self::Ended => !invitation.is_live(),
            Self::All => true,
        }
    }
}

/// The table's filter and the invitation opened.
#[derive(Debug, Clone, Copy)]
pub(super) struct TableState {
    pub(super) query: RwSignal<String>,
    pub(super) shown: RwSignal<Shown>,
    pub(super) open: RwSignal<Option<String>>,
}

impl TableState {
    pub(super) fn new() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            shown: RwSignal::new(Shown::Live),
            open: RwSignal::new(None),
        }
    }
}
