//! What clients said of the collaboration and agreed to publish, as anyone
//! reads it.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::features::discussion::DiscussionView;
use crate::i18n::Locale;
use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TestimonialView {
    pub(crate) id: String,
    pub(crate) name: String,
    /// Shown only when its author agreed to it.
    pub(crate) organisation: Option<String>,
    pub(crate) text: String,
    pub(crate) language: Locale,
    pub(crate) published: Moment,
}

/// A testimonial, and what readers say about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TestimonialPageView {
    pub(crate) testimonial: TestimonialView,
    pub(crate) discussion: Option<DiscussionView>,
}

#[cfg(feature = "ssr")]
impl From<client_application::TestimonialDto> for TestimonialView {
    fn from(told: client_application::TestimonialDto) -> Self {
        Self {
            id: told.id.to_string(),
            name: told.name,
            organisation: told.organisation,
            text: told.text,
            language: told.language.into(),
            published: told.published_at.into(),
        }
    }
}

/// Every testimonial, the latest first.
#[server]
pub(crate) async fn list_testimonials() -> Result<Vec<TestimonialView>, AppError> {
    use client_application::ListTestimonials;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    Ok(app_state()?
        .testimonials
        .handle(ListTestimonials)
        .await
        .map_err(|error| AppError::failed(&error, "list the testimonials"))?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// A testimonial, or `None` unless it is published.
#[server]
pub(crate) async fn fetch_testimonial(id: String) -> Result<Option<TestimonialPageView>, AppError> {
    use client_application::{ClientError, GetTestimonial};
    use discussion_domain::TargetKind;
    use sk_kernel::QueryHandler;

    use crate::features::discussion::discussion_about;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;

    let told = match state.testimonials.handle(GetTestimonial { id }).await {
        Ok(told) => told,
        Err(ClientError::UnknownFeedback) => return Ok(None),
        Err(error) => return Err(AppError::failed(&error, "read a testimonial")),
    };

    let discussion =
        discussion_about(TargetKind::Testimonial, told.id, &state, &actor().await?).await;
    Ok(Some(TestimonialPageView {
        testimonial: told.into(),
        discussion,
    }))
}
