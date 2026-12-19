//! The owner's dashboard: where their applications stand, what to do next,
//! what happened lately and what the public site shows. Drawn from the
//! resume, identity, portfolio and site contexts.

mod api;
#[cfg(feature = "ssr")]
mod board;
mod model;

pub(crate) use api::fetch_dashboard;
pub(crate) use model::{
    CircuitView, DashboardView, EntryView, Event, ReadView, ReaderMark, SiteView, TodoView,
};
