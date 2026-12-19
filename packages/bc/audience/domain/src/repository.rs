use std::future::Future;

use chrono::NaiveDate;
use sk_kernel::RepositoryError;

use crate::{HourlyCount, PageView};

/// Persistence port for the traffic totals.
pub trait TrafficRepository: Send + Sync {
    /// Adds one to the totals `view` counts for.
    fn count(&self, view: &PageView) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every total from `from` to `to`, both days included.
    fn counts(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> impl Future<Output = Result<Vec<HourlyCount>, RepositoryError>> + Send;
}
