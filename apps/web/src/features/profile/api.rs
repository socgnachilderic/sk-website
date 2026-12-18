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
    use identity_application::queries::GetOwnerProfile;
    use resume_application::catalogue::GetProfile;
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

    let Some(owner) = owner else {
        return Ok(None);
    };
    // Without the résumé's titles the account's still names the owner.
    let profile = state
        .get_profile
        .handle(GetProfile)
        .await
        .inspect_err(|error| tracing::error!(?error, "cannot read the résumé profile"))
        .unwrap_or_default();
    Ok(Some(OwnerIdentity::new(owner, profile)))
}
