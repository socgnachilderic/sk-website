#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::OwnerIdentity;

/// Reads the owner's public identity; `None` until the owner is registered.
#[server]
pub(crate) async fn fetch_owner_identity() -> Result<Option<OwnerIdentity>, ServerFnError> {
    use identity_application::queries::GetOwnerProfile;
    use sk_kernel::QueryHandler;

    use crate::server::AppState;

    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("application state is not configured"))?;

    let owner = state
        .get_owner_profile
        .handle(GetOwnerProfile)
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the owner profile");
            ServerFnError::new("cannot read the owner profile")
        })?;

    Ok(owner.map(OwnerIdentity::from))
}
