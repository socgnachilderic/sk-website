//! What the clients agreed to, for the portfolio: a case study drawn from a
//! client's project is read through the port it declares.

use std::sync::Arc;

use client_application::ReadStory;
use portfolio_application::ClientAgreements;
use sk_kernel::{QueryHandler, RepositoryError};
use uuid::Uuid;

use super::state::Feedbacks;

/// [`ClientAgreements`] over the client context.
#[derive(Debug, Clone)]
pub(crate) struct SiteAgreements(pub(super) Arc<Feedbacks>);

impl ClientAgreements for SiteAgreements {
    async fn kept_private(&self, project: Uuid) -> Result<Option<Vec<String>>, RepositoryError> {
        self.0
            .handle(ReadStory { project })
            .await
            .map_err(RepositoryError::storage)
    }
}
