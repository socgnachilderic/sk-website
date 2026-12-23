//! In-memory double of the traffic repository, for the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::sync::Mutex;

use audience_domain::{HourlyCount, PageView, TrafficRepository};
use chrono::{NaiveDate, Timelike};
use sk_kernel::RepositoryError;

#[derive(Debug, Default)]
pub(crate) struct InMemoryTraffic {
    views: Mutex<Vec<PageView>>,
}

impl InMemoryTraffic {
    pub(crate) fn views(&self) -> Vec<PageView> {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl TrafficRepository for InMemoryTraffic {
    async fn count(&self, view: &PageView) -> Result<(), RepositoryError> {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(view.clone());
        Ok(())
    }

    async fn counts(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<HourlyCount>, RepositoryError> {
        let mut counts: Vec<HourlyCount> = Vec::new();

        for view in self
            .views()
            .into_iter()
            .filter(|view| (from..=to).contains(&view.day()))
        {
            let hour = u8::try_from(view.at.hour()).unwrap_or(0);

            match counts.iter_mut().find(|count| {
                count.day == view.day()
                    && count.hour == hour
                    && count.page == view.page
                    && count.source == view.source
            }) {
                Some(count) => count.views += 1,
                None => counts.push(HourlyCount {
                    day: view.day(),
                    hour,
                    page: view.page,
                    source: view.source,
                    views: 1,
                }),
            }
        }

        Ok(counts)
    }
}
