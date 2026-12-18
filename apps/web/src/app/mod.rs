//! Application shell, router, site frame and pages.

mod layout;
mod lazy_pages;
mod pages;
mod root;
pub(crate) mod routes;

pub use root::{App, shell};
