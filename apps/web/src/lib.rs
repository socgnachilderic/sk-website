//! The website, rendered on the server then hydrated in the browser.
//!
//! The same crate compiles twice:
//! - with `ssr`: the Axum server (`src/main.rs`) renders pages and runs the
//!   server functions, which call the application layer of each bounded context;
//! - with `hydrate`: a WebAssembly bundle makes the rendered pages interactive.

#![recursion_limit = "256"]
#![allow(
    unreachable_pub,
    reason = "`#[component]` generates `pub` props structs next to `pub(crate)` components"
)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Leptos components take their props by value"
)]

pub mod app;
mod features;
// The `i18n` module `leptos_i18n` generates from `locales/` (see `build.rs`).
include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));
#[cfg(feature = "ssr")]
pub mod server;
mod shared;

/// Entry point of the WebAssembly bundle.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    // `hydrate_lazy`: a page opened directly may be a lazy route, whose code
    // loads before it hydrates.
    leptos::mount::hydrate_lazy(app::App);
}
