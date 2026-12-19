#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::OwnerIdentity;

/// Reads the owner's public identity, with the job titles of the résumé;
/// `None` until the owner is registered.
#[server]
pub(crate) async fn fetch_owner_identity() -> Result<Option<OwnerIdentity>, ServerFnError> {
    use crate::server::AppState;

    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("application state is not configured"))?;
    crate::server::owner::identity(&state)
        .await
        .map_err(|error| {
            tracing::error!(%error, "cannot read the owner profile");
            ServerFnError::new("cannot read the owner profile")
        })
}
