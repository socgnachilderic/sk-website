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

    use super::SentPresentationView;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    let reader = actor().await?;
    let reading = state
        .read_sent_presentation
        .handle(ReadSentPresentation {
            actor: reader.clone(),
            id,
        })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the presentation");
            ServerFnError::new("cannot read the presentation")
        })?;
    Ok(match reading {
        Reading::Readable(presentation) => {
            let mut view = SentPresentationView::from(*presentation);
            view.phone = crate::server::owner::phone(&state, &reader).await;
            SentView::Readable(Box::new(view))
        }
        Reading::SignInRequired => SentView::SignInRequired(pending().await?),
        Reading::Expired => SentView::Expired,
        Reading::Revoked => SentView::Revoked,
        Reading::NotFound => SentView::NotFound,
    })
}

/// What the page of a sent presentation reports: seconds per spot written
/// `hook:5,section-2:12`, and the spot whose project was opened. Only an
/// invited recruiter's reading is kept; the owner's, a visitor's, or a
/// report naming nothing of the presentation is dropped without a word.
/// The page may send it as a beacon while it closes, as a plain form.
#[server]
pub(crate) async fn record_reading(
    snapshot: String,
    stays: String,
    opened: Option<String>,
) -> Result<(), ServerFnError> {
    use resume_application::sent::RecordReading;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .record_reading
        .handle(RecordReading {
            actor: actor().await?,
            snapshot,
            stays: parse_stays(&stays),
            opened: opened.filter(|spot| !spot.is_empty()),
        })
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(?error, "cannot record a reading");
            ServerFnError::new("cannot record a reading")
        })
}

/// `hook:5,section-2:12` as pairs; anything malformed is left out.
#[cfg(any(feature = "ssr", test))]
fn parse_stays(stays: &str) -> Vec<(String, u32)> {
    stays
        .split(',')
        .filter_map(|pair| {
            let (spot, seconds) = pair.trim().rsplit_once(':')?;
            Some((spot.to_owned(), seconds.parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_stays;

    #[test]
    fn stays_read_back_from_the_page_s_report() {
        assert_eq!(
            parse_stays("hook:5, section-2:12,bad,profile:-1,section-3:"),
            [("hook".to_owned(), 5), ("section-2".to_owned(), 12)]
        );
        assert_eq!(parse_stays(""), Vec::<(String, u32)>::new());
    }
}
