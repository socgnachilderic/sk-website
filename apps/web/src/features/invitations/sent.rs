#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! A presentation as it was sent, read by the recruiter invited to it.

use leptos::prelude::*;

use super::SentView;

/// The link opened in this browser, if it still works.
#[cfg(feature = "ssr")]
pub(super) async fn pending() -> Result<Option<super::EntryView>, ServerFnError> {
    use identity_application::invitations::PreviewLink;
    use identity_domain::access::LinkPurpose;
    use sk_kernel::QueryHandler;

    use crate::server::session::{self, app_state};

    let Some(link) = session::cookie(session::ENTRY).await? else {
        return Ok(None);
    };
    Ok(app_state()?
        .invitations
        .handle(PreviewLink { link })
        .await
        .ok()
        .map(|preview| super::EntryView {
            first_name: preview.first_name,
            invitation: preview.purpose == LinkPurpose::Invitation,
        }))
}

/// The presentation sent at `id`: readable by the owner, and by the
/// recruiter invited to it while their access lasts. Its visits are
/// recorded.
#[server]
pub(crate) async fn fetch_sent_presentation(id: String) -> Result<SentView, ServerFnError> {
    use resume_application::sent::{ReadSentPresentation, Reading};
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let reading = app_state()?
        .read_sent_presentation
        .handle(ReadSentPresentation {
            actor: actor().await?,
            id,
        })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the presentation");
            ServerFnError::new("cannot read the presentation")
        })?;
    Ok(match reading {
        Reading::Readable(presentation) => SentView::Readable(Box::new((*presentation).into())),
        Reading::SignInRequired => SentView::SignInRequired(pending().await?),
        Reading::Expired => SentView::Expired,
        Reading::Revoked => SentView::Revoked,
        Reading::NotFound => SentView::NotFound,
    })
}
