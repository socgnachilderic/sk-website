#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use crate::shared::error::AppError;

/// The host of the site (name, address, contact), or `None` while it is not
/// set (`HOSTING_PROVIDER`).
#[allow(
    clippy::unused_async,
    reason = "server functions are async, even those that read only settings"
)]
#[server]
pub(crate) async fn fetch_hosting() -> Result<Option<String>, AppError> {
    use crate::server::session::app_state;

    Ok(app_state()?.site().hosting().map(ToOwned::to_owned))
}
