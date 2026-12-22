#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::OwnerIdentity;
use crate::shared::error::AppError;

/// Reads the owner's public identity, with the job titles of the résumé;
/// `None` until the owner is registered.
#[server]
pub(crate) async fn fetch_owner_identity() -> Result<Option<OwnerIdentity>, AppError> {
    use crate::server::session::app_state;

    crate::server::owner::identity(&app_state()?)
        .await
        .map_err(|error| AppError::failed(&error, "read the owner profile"))
}
