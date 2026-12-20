//! What the workshop's lists share: their state kept in the address, and
//! the rows ticked for an action on several at once.

mod address;
mod selection;

pub(crate) use address::ListAddress;
pub(crate) use selection::{PickPage, PickRow, Selection, SelectionBar};
