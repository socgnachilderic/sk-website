//! The website owner's profile, read from the identity bounded context.

mod api;
mod components;
mod model;

pub(crate) use api::fetch_owner_profile;
pub(crate) use components::{About, Hero};
pub(crate) use model::OwnerProfile;
