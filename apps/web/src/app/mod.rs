//! Application shell, router, site frame and pages.

pub(crate) mod layout;
mod lazy_pages;
pub(crate) mod pages;
mod root;
pub(crate) mod routes;

pub use root::{App, shell};

/// The scripts written in the pages, run before the bundle loads: the only
/// inline ones the content policy lets through by their text. A new one is
/// added here, or browsers refuse it.
#[cfg(feature = "ssr")]
pub(crate) fn inline_scripts() -> [String; 4] {
    [
        root::HEAD_SCRIPT.to_owned(),
        layout::EARLY_DOCK.to_owned(),
        pages::EARLY_STEP.to_owned(),
        pages::start_script(),
    ]
}
