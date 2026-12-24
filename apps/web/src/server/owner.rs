//! The owner's public identity, as the pages and the PDF name them.

use identity_application::IdentityError;
use identity_application::queries::GetOwnerProfile;
use resume_application::catalogue::GetProfile;
use sk_kernel::{Actor, QueryHandler, Visibility};

use super::AppState;
use crate::features::profile::OwnerIdentity;

/// The owner's phone number, for those the owner opened restricted contents
/// to (recruiters); `None` for anyone else, or when none is known.
pub(crate) async fn phone(state: &AppState, actor: &Actor) -> Option<String> {
    if !Visibility::Restricted.admits(actor) {
        return None;
    }

    state
        .get_owner_profile
        .handle(GetOwnerProfile)
        .await
        .inspect_err(|error| tracing::error!(%error, "cannot read the owner's phone"))
        .ok()
        .flatten()
        .and_then(|owner| owner.phone_number)
}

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
