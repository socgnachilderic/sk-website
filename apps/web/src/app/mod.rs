//! Application shell, router, site frame and pages.

pub(crate) mod layout;
mod lazy_pages;
pub(crate) mod pages;
mod root;
pub(crate) mod routes;

pub use root::{App, shell};
