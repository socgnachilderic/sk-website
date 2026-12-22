//! The owner's availability for a new position and for a mission: shown on the
//! home page (a line on the first screen, a board in the contact card) and in the link preview, stated from the administration. Backed
//! by the resume bounded context.

mod api;
mod board;
mod headline;
mod model;

use leptos::prelude::*;

use crate::shared::error::AppError;

pub(crate) use api::{StateAvailability, fetch_admin_availabilities};
pub(crate) use board::AvailabilityBoard;
pub(crate) use headline::AvailabilityHeadline;
pub(crate) use model::{AvailabilityView, Status, share_line};

/// The availability, read once per page load, before the page is sent: the
/// link preview carries it.
pub(crate) type AvailabilityResource = OnceResource<Result<Vec<AvailabilityView>, AppError>>;

pub(crate) fn provide_availabilities() -> AvailabilityResource {
    let resource = OnceResource::new_blocking(api::fetch_availabilities());
    provide_context(resource);
    resource
}
