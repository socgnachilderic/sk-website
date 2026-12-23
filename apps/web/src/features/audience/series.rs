use super::{SlotView, TrafficView};
use crate::shared::i18n::{Date, Moment};

/// The traffic of the last days, sorted into the reader's own days and
/// hours: the server counts in UTC, the browser shows its own time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Series {
    /// Every day of the period, today last.
    pub(crate) days: Vec<DayPoint>,
    /// Totals of the period before, of the same length.
    pub(crate) before: DayPoint,
    /// Pages read per hour of the reader's day, over the period.
    pub(crate) hours: [u32; 24],
}

/// One day: what the public read, and how often recruiters opened what was
/// sent to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DayPoint {
    pub(crate) day: Date,
    pub(crate) views: u32,
    pub(crate) visits: u32,
    pub(crate) reads: u32,
}

impl DayPoint {
    fn empty(day: Date) -> Self {
        Self {
            day,
            views: 0,
            visits: 0,
            reads: 0,
        }
    }
}

impl Series {
    /// The last `days` days up to `now`'s day, in the browser's time once
    /// `hydrated` (in UTC before, as the server drew them).
    pub(crate) fn of(
        traffic: &TrafficView,
        reads: &[Moment],
        days: u16,
        now: Moment,
        hydrated: bool,
    ) -> Self {
        let length = i64::from(days.max(1));
        let today = now.shown(hydrated).day.epoch_days();
        let first = today - length + 1;
        let mut points: Vec<DayPoint> = (first..=today)
            .map(|day| DayPoint::empty(Date::from_epoch_days(day)))
            .collect();
        let mut before = DayPoint::empty(Date::from_epoch_days(first - length));
        let mut hours = [0; 24];
        let place = |at: Moment| -> Option<(Option<usize>, u32)> {
            let clock = at.shown(hydrated);
            let day = clock.day.epoch_days();

            if (first..=today).contains(&day) {
                Some((usize::try_from(day - first).ok(), clock.hour))
            } else if (first - length..first).contains(&day) {
                Some((None, clock.hour))
            } else {
                None
            }
        };

        for SlotView { at, views, visits } in &traffic.slots {
            match place(*at) {
                Some((Some(index), hour)) => {
                    if let Some(point) = points.get_mut(index) {
                        point.views += views;
                        point.visits += visits;
                    }

                    if let Some(total) = usize::try_from(hour)
                        .ok()
                        .and_then(|hour| hours.get_mut(hour))
                    {
                        *total += views;
                    }
                }
                Some((None, _)) => {
                    before.views += views;
                    before.visits += visits;
                }
                None => {}
            }
        }

        for at in reads {
            match place(*at) {
                Some((Some(index), _)) => {
                    if let Some(point) = points.get_mut(index) {
                        point.reads += 1;
                    }
                }
                Some((None, _)) => before.reads += 1,
                None => {}
            }
        }

        Self {
            days: points,
            before,
            hours,
        }
    }

    pub(crate) fn total(&self) -> DayPoint {
        self.days.iter().fold(
            DayPoint::empty(self.days.last().map_or(self.before.day, |point| point.day)),
            |total, point| DayPoint {
                views: total.views + point.views,
                visits: total.visits + point.visits,
                reads: total.reads + point.reads,
                ..total
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3_600_000;
    /// 2026-12-18T00:00Z.
    const DEC_18: i64 = 1_797_552_000_000;

    fn slot(hours_after: i64, views: u32, visits: u32) -> SlotView {
        SlotView {
            at: Moment(DEC_18 + hours_after * HOUR),
            views,
            visits,
        }
    }

    #[test]
    fn hours_fall_into_their_day_and_the_period_before() {
        let traffic = TrafficView {
            slots: vec![
                slot(-80, 9, 9),
                slot(-30, 4, 2),
                slot(9, 3, 1),
                slot(9 + 24, 5, 5),
                slot(21 + 24, 1, 0),
            ],
            sources: Vec::new(),
            pages: Vec::new(),
        };
        let reads = [Moment(DEC_18 + 10 * HOUR), Moment(DEC_18 - 40 * HOUR)];
        let now = Moment(DEC_18 + 30 * HOUR);

        let series = Series::of(&traffic, &reads, 2, now, false);

        let days: Vec<(u32, u32, u32, u32)> = series
            .days
            .iter()
            .map(|point| (point.day.day, point.views, point.visits, point.reads))
            .collect();
        assert_eq!(days, [(18, 3, 1, 1), (19, 6, 5, 0)]);
        assert_eq!(
            (
                series.before.views,
                series.before.visits,
                series.before.reads
            ),
            (4, 2, 1),
            "80 hours back is out of both periods"
        );
        assert_eq!((series.hours[9], series.hours[21]), (8, 1));
        assert_eq!(series.total().visits, 6);
    }
}
