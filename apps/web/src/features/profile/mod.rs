//! The owner's public identity, read from the identity bounded context.

mod api;
mod components;
mod model;

use leptos::prelude::*;

pub(crate) use api::fetch_owner_identity;
pub(crate) use components::Hero;
pub(crate) use model::OwnerIdentity;

/// The owner's identity, read once per page load and shared by the header,
/// the footer and the pages.
pub(crate) type OwnerResource = OnceResource<Result<Option<OwnerIdentity>, ServerFnError>>;

/// Starts reading the owner's identity. The resource is blocking: the server
/// waits for it before sending the page, so the title and the link previews
/// carry the name.
pub(crate) fn provide_owner() {
    provide_context::<OwnerResource>(OnceResource::new_blocking(fetch_owner_identity()));
}

/// The resource started by [`provide_owner`].
pub(crate) fn use_owner() -> OwnerResource {
    expect_context()
}
