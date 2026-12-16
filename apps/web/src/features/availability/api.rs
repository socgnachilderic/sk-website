#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::AvailabilityView;

/// The availabilities the owner stated, for every visitor.
#[server]
pub(crate) async fn fetch_availabilities() -> Result<Vec<AvailabilityView>, ServerFnError> {
    use resume_application::GetAvailabilities;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let stated = app_state()?
        .get_availabilities
        .handle(GetAvailabilities)
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the availability");
            ServerFnError::new("cannot read the availability")
        })?;
    Ok(stated
        .iter()
        .filter_map(AvailabilityView::from_dto)
        .collect())
}

/// Both availabilities, stated or not, for the owner's administration. Sends
/// anyone else to the sign-in page.
#[server]
pub(crate) async fn fetch_admin_availabilities(
    language: String,
) -> Result<Vec<AvailabilityView>, ServerFnError> {
    use resume_application::GetAvailabilities;
    use sk_kernel::{Grant, QueryHandler};

    use crate::app::routes::Page;
    use crate::server::session::{self, app_state};
    use crate::shared::i18n::Lang;

    if !session::actor().await?.holds(Grant::Owner) {
        // A page being rendered is redirected (302) instead.
        session::forbid();
        let lang = Lang::from_code(&language).unwrap_or(Lang::FALLBACK);
        leptos_axum::redirect(Page::SignIn.path(lang));
        return Err(ServerFnError::new("the owner's session is required"));
    }
    let stated = app_state()?
        .get_availabilities
        .handle(GetAvailabilities)
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the availability");
            ServerFnError::new("cannot read the availability")
        })?;
    Ok(AvailabilityView::both(stated))
}

/// The owner states their availability for one kind of work. Anyone else is
/// refused with `403 Forbidden`, by the use case itself.
#[server]
pub(crate) async fn state_availability(
    kind: String,
    status: String,
) -> Result<AvailabilityView, ServerFnError> {
    use resume_application::{ResumeError, StateAvailability};
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let actor = session::actor().await?;
    match app_state()?
        .state_availability
        .handle(StateAvailability {
            actor,
            kind,
            status,
        })
        .await
    {
        Ok(stated) => AvailabilityView::from_dto(&stated)
            .ok_or_else(|| ServerFnError::new("unknown availability")),
        Err(ResumeError::AccessDenied(_)) => {
            session::forbid();
            Err(ServerFnError::new("only the owner states the availability"))
        }
        Err(ResumeError::Invalid(error)) => {
            if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
                response.set_status(axum::http::StatusCode::BAD_REQUEST);
            }
            Err(ServerFnError::new(error.to_string()))
        }
        Err(error) => {
            tracing::error!(?error, "cannot state the availability");
            Err(ServerFnError::new("cannot state the availability"))
        }
    }
}
