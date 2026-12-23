use std::collections::BTreeMap;
use std::sync::Arc;

use audience_domain::{HourlyCount, Source, TrafficRepository};
use chrono::NaiveDate;
use sk_kernel::{Actor, Grant, QueryHandler};

use crate::AudienceError;

/// The longest period a report covers.
const LONGEST: i64 = 400;
/// The pages a report ranks.
const PAGES: usize = 8;

/// The owner's report of the traffic from `from` to `to`, both included.
#[derive(Debug, Clone)]
pub struct GetTraffic {
    pub actor: Actor,
    pub from: NaiveDate,
    pub to: NaiveDate,
}

/// The traffic of a period, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrafficReport {
    /// Every hour some page was read, in order: the reader's browser sorts
    /// them into its own days and hours.
    pub slots: Vec<SlotDto>,
    /// Visits per source family, in the families' order, `Within` aside.
    pub sources: Vec<(Source, u32)>,
    /// The most read pages, the most read first.
    pub pages: Vec<(String, u32)>,
}

/// An hour of a day, in UTC, when pages were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotDto {
    pub day: NaiveDate,
    /// 0 to 23.
    pub hour: u8,
    /// Pages read.
    pub views: u32,
    /// Pages a reader arrived with: the visits.
    pub visits: u32,
}

impl TrafficReport {
    fn of(counts: &[HourlyCount]) -> Self {
        let mut slots: BTreeMap<(NaiveDate, u8), SlotDto> = BTreeMap::new();
        let mut sources: BTreeMap<Source, u32> = BTreeMap::new();
        let mut pages: BTreeMap<&str, u32> = BTreeMap::new();

        for count in counts {
            let slot = slots.entry((count.day, count.hour)).or_insert(SlotDto {
                day: count.day,
                hour: count.hour,
                views: 0,
                visits: 0,
            });
            slot.views += count.views;

            if count.source.starts_a_visit() {
                slot.visits += count.views;
                *sources.entry(count.source).or_default() += count.views;
            }

            *pages.entry(count.page.as_str()).or_default() += count.views;
        }

        let mut pages: Vec<(String, u32)> = pages
            .into_iter()
            .map(|(page, views)| (page.to_owned(), views))
            .collect();
        pages.sort_by(|(a, first), (b, second)| second.cmp(first).then_with(|| a.cmp(b)));
        pages.truncate(PAGES);
        Self {
            slots: slots.into_values().collect(),
            sources: Source::ALL
                .into_iter()
                .filter(|source| source.starts_a_visit())
                .map(|source| (source, sources.get(&source).copied().unwrap_or(0)))
                .collect(),
            pages,
        }
    }
}

#[derive(Debug)]
pub struct GetTrafficHandler<R> {
    traffic: Arc<R>,
}

impl<R> GetTrafficHandler<R> {
    pub fn new(traffic: Arc<R>) -> Self {
        Self { traffic }
    }
}

impl<R: TrafficRepository> QueryHandler<GetTraffic> for GetTrafficHandler<R> {
    type Output = TrafficReport;
    type Error = AudienceError;

    async fn handle(&self, query: GetTraffic) -> Result<TrafficReport, AudienceError> {
        query.actor.require(Grant::Owner)?;
        let length = (query.to - query.from).num_days();

        if !(0..LONGEST).contains(&length) {
            return Err(AudienceError::Period { most: LONGEST });
        }

        let counts = self.traffic.counts(query.from, query.to).await?;
        Ok(TrafficReport::of(&counts))
    }
}

#[cfg(test)]
mod tests {
    use audience_domain::{PagePath, PageView};
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::testing::InMemoryTraffic;

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).expect("a day")
    }

    async fn read(traffic: &InMemoryTraffic, page: &str, source: Source, day: u32, hour: u32) {
        traffic
            .count(&PageView {
                page: PagePath::parse(page).expect("a page"),
                source,
                at: Utc
                    .with_ymd_and_hms(2026, 12, day, hour, 5, 0)
                    .single()
                    .expect("a moment"),
            })
            .await
            .expect("counted");
    }

    #[tokio::test]
    async fn a_report_totals_each_hour_and_ranks_the_pages() {
        let traffic = Arc::new(InMemoryTraffic::default());
        read(&traffic, "/", Source::Search, 10, 9).await;
        read(&traffic, "/projects", Source::Within, 10, 9).await;
        read(&traffic, "/projects", Source::Social, 12, 21).await;
        read(&traffic, "/resume", Source::Direct, 30, 8).await;

        let report = GetTrafficHandler::new(traffic)
            .handle(GetTraffic {
                actor: owner(),
                from: day(10),
                to: day(13),
            })
            .await
            .expect("reported");

        let slots: Vec<(NaiveDate, u8, u32, u32)> = report
            .slots
            .iter()
            .map(|slot| (slot.day, slot.hour, slot.views, slot.visits))
            .collect();
        assert_eq!(slots, [(day(10), 9, 2, 1), (day(12), 21, 1, 1)]);
        assert_eq!(
            report.sources,
            [
                (Source::Search, 1),
                (Source::Social, 1),
                (Source::Direct, 0),
                (Source::Referral, 0)
            ]
        );
        assert_eq!(
            report.pages,
            [("/projects".to_owned(), 2), ("/".to_owned(), 1)]
        );
    }

    #[tokio::test]
    async fn only_the_owner_reads_the_traffic_over_a_sensible_period() {
        let handler = GetTrafficHandler::new(Arc::new(InMemoryTraffic::default()));
        let visitor = handler
            .handle(GetTraffic {
                actor: Actor::Visitor,
                from: day(1),
                to: day(2),
            })
            .await;
        assert!(matches!(visitor, Err(AudienceError::AccessDenied(_))));
        let backwards = handler
            .handle(GetTraffic {
                actor: owner(),
                from: day(3),
                to: day(2),
            })
            .await;
        assert!(matches!(backwards, Err(AudienceError::Period { .. })));
    }
}
