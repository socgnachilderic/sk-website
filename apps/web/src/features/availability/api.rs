#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::AvailabilityView;
use super::model::{Kind, Status};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// The availabilities the owner stated, for every visitor.
#[server]
pub(crate) async fn fetch_availabilities() -> Result<Vec<AvailabilityView>, AppError> {
    use resume_application::GetAvailabilities;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let stated = app_state()?
        .get_availabilities
        .handle(GetAvailabilities)
        .await
        .map_err(|error| AppError::failed(&error, "read the availability"))?;
    Ok(stated
        .iter()
        .filter_map(AvailabilityView::from_dto)
        .collect())
}

/// Both availabilities, stated or not, for the owner's administration. Sends
/// anyone else to the sign-in page.
#[server]
pub(crate) async fn fetch_admin_availabilities(
    language: Locale,
) -> Result<Vec<AvailabilityView>, AppError> {
    use resume_application::GetAvailabilities;
    use sk_kernel::QueryHandler;

    use crate::server::session::{app_state, owner_or_sign_in};

    owner_or_sign_in(language).await?;
    let stated = app_state()?
        .get_availabilities
        .handle(GetAvailabilities)
        .await
        .map_err(|error| AppError::failed(&error, "read the availability"))?;
    Ok(AvailabilityView::both(stated))
}

/// The owner states their availability for one kind of work. Anyone else is
/// refused with `403 Forbidden`, by the use case itself.
#[server]
pub(crate) async fn state_availability(
    kind: Kind,
    status: Status,
) -> Result<AvailabilityView, AppError> {
    use resume_application::{ResumeError, StateAvailability};
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    let actor = actor().await?;

    match app_state()?
        .state_availability
        .handle(StateAvailability {
            actor,
            kind: kind.code().to_owned(),
            status: status.code().to_owned(),
        })
        .await
    {
        Ok(stated) => AvailabilityView::from_dto(&stated)
            .ok_or_else(|| AppError::failed(&stated.kind, "show the availability stated")),
        Err(ResumeError::AccessDenied(_)) => Err(AppError::forbidden()),
        Err(ResumeError::Invalid(error)) => Err(AppError::rule(&error)),
        Err(error) => Err(AppError::failed(&error, "state the availability")),
    }
}
