//! The owner's public identity, as the pages and the PDF name them.

use identity_application::IdentityError;
use identity_application::queries::GetOwnerProfile;
use resume_application::catalogue::GetProfile;
use sk_kernel::QueryHandler;

use super::AppState;
use crate::features::profile::OwnerIdentity;

/// The owner's identity, with the job titles of the résumé; `None` until
/// the owner is registered.
///
/// # Errors
///
/// When the owner's account cannot be read. Without the résumé's titles the
/// account's still name the owner.
pub(crate) async fn identity(state: &AppState) -> Result<Option<OwnerIdentity>, IdentityError> {
    let Some(owner) = state.get_owner_profile.handle(GetOwnerProfile).await? else {
        return Ok(None);
    };
    let profile = state
        .get_profile
        .handle(GetProfile)
        .await
        .inspect_err(|error| tracing::error!(?error, "cannot read the résumé profile"))
        .unwrap_or_default();
    Ok(Some(OwnerIdentity::new(owner, profile)))
}
