//! The geometry of the journey: where the marble stands for a given scroll
//! position. Pure functions over a path sampled once in the browser.

use crate::shared::browser::Point;

/// Where the marble stops for each chapter, in drawing units. The last two
/// chapters (the long loop and the response) stop at the end of the rail.
pub(super) const ANCHORS: [Point; 6] = [
    (200.0, 214.0),
    (172.0, 330.0),
    (437.0, 352.0),
    (300.0, 486.0),
    (240.0, 640.0),
    (540.0, 400.0),
];

/// The chapters of the journey: the greeting, then the seven steps.
pub(super) const CHAPTERS: usize = 8;

/// The years marked on the way back, from the bottom of the rail up.
pub(super) const TICKS: [f64; 5] = [600.0, 500.0, 400.0, 300.0, 200.0];
pub(super) const TICKS_X: f64 = 540.0;

/// The chapter whose stop starts the way back, where the ticks are.
const WAY_BACK: usize = 4;

/// A path sampled every `spacing` units, from its start to its end.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Track {
    spacing: f64,
    total: f64,
    points: Vec<Point>,
}

impl Track {
    /// `points` are the samples at lengths `0, spacing, 2 × spacing…` and the
    /// last one at `total`. `None` with fewer than two points.
    pub(super) fn new(spacing: f64, total: f64, points: Vec<Point>) -> Option<Self> {
        (points.len() >= 2 && spacing > 0.0).then_some(Self {
            spacing,
            total,
            points,
        })
    }

    pub(super) fn total(&self) -> f64 {
        self.total
    }

    fn length_of(&self, index: usize) -> f64 {
        #[allow(clippy::cast_precision_loss, reason = "a few thousand samples at most")]
        (index as f64 * self.spacing).min(self.total)
    }

    /// The point `length` units along the path.
    pub(super) fn point_at(&self, length: f64) -> Point {
        let length = length.clamp(0.0, self.total);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the length is clamped to the path, so the index is small and positive"
        )]
        let index = ((length / self.spacing).floor() as usize).min(self.points.len() - 2);
        let (start, end) = (self.length_of(index), self.length_of(index + 1));

        let ratio = if end > start {
            (length - start) / (end - start)
        } else {
            0.0
        };

        let (a, b) = (self.points[index], self.points[index + 1]);
        (a.0 + (b.0 - a.0) * ratio, a.1 + (b.1 - a.1) * ratio)
    }

    /// The length, at or after `from`, of the sample closest to `target`
    /// for the given distance.
    fn nearest(&self, from: f64, target: Point, distance: impl Fn(Point, Point) -> f64) -> f64 {
        (0..self.points.len())
            .map(|index| (self.length_of(index), self.points[index]))
            .filter(|(length, _)| *length >= from)
            .min_by(|a, b| distance(a.1, target).total_cmp(&distance(b.1, target)))
            .map_or(from, |(length, _)| length)
    }
}

fn squared(a: Point, b: Point) -> f64 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)
}

fn manhattan(a: Point, b: Point) -> f64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// The marble's stop for each chapter, and the lengths at which it passes
/// each year of the way back.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stops {
    pub(super) chapters: Vec<f64>,
    pub(super) ticks: Vec<f64>,
}

impl Stops {
    /// Each anchor's stop is searched after the previous one, so the marble
    /// never runs backwards where the rail passes near itself.
    pub(super) fn measure(track: &Track) -> Self {
        let mut chapters = Vec::with_capacity(CHAPTERS);
        let mut from = 0.0;

        for anchor in ANCHORS {
            from = track.nearest(from, anchor, squared);
            chapters.push(from);
        }

        chapters.resize(CHAPTERS, track.total());

        let ticks = TICKS
            .iter()
            .map(|&y| track.nearest(chapters[WAY_BACK], (TICKS_X, y), manhattan))
            .collect();

        Self { chapters, ticks }
    }

    /// How far along the rail the marble is for a reading `progress`
    /// (`0` for the greeting, `7` for the response).
    pub(super) fn length_at(&self, progress: f64) -> f64 {
        let last = self.chapters.len() - 1;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "progress is clamped to the chapters"
        )]
        let index = (progress.max(0.0).floor() as usize).min(last);

        if index == last {
            return self.chapters[last];
        }

        #[allow(clippy::cast_precision_loss, reason = "a handful of chapters")]
        let fraction = progress - index as f64;
        self.chapters[index] + (self.chapters[index + 1] - self.chapters[index]) * fraction
    }

    /// How many years of the way back the marble has passed.
    pub(super) fn ticks_passed(&self, length: f64) -> usize {
        self.ticks
            .iter()
            .filter(|&&tick| length >= tick - 1.0)
            .count()
    }
}

/// The reading progress through the chapters, from their `(top, height)` in
/// the viewport and the line where the eye rests: `n` when chapter `n`'s
/// middle crosses that line, fractions in between.
pub(super) fn progress(chapters: &[(f64, f64)], focus: f64) -> f64 {
    let mut value = 0.0;

    for (index, &(top, height)) in chapters.iter().enumerate() {
        if top <= focus {
            #[allow(clippy::cast_precision_loss, reason = "a handful of chapters")]
            let index = index as f64;

            let through = if height > 0.0 {
                ((focus - top) / height).min(1.0)
            } else {
                1.0
            };

            value = index + through - 0.5;
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "a handful of chapters")]
    let last = chapters.len().saturating_sub(1) as f64;
    value.clamp(0.0, last)
}

/// The chapter being read.
pub(super) fn step(progress: f64) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "progress is a small positive number"
    )]
    let step = progress.max(0.0).round() as usize;
    step
}

/// The domain chapter turns the drawing into the architect's view.
pub(super) fn shows_schema(progress: f64) -> bool {
    progress > 2.5 && progress < 3.5
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight rail from (0, 0) to (100, 0), sampled every 10 units.
    fn straight() -> Track {
        let points = (0..=10).map(|x| (f64::from(x) * 10.0, 0.0)).collect();
        Track::new(10.0, 100.0, points).expect("valid track")
    }

    #[test]
    fn interpolates_between_samples() {
        let track = straight();
        assert_eq!(track.point_at(25.0), (25.0, 0.0));
        assert_eq!(track.point_at(-5.0), (0.0, 0.0));
        assert_eq!(track.point_at(250.0), (100.0, 0.0));
    }

    #[test]
    fn the_last_sample_may_be_closer_than_the_spacing() {
        let track = Track::new(10.0, 15.0, vec![(0.0, 0.0), (10.0, 0.0), (15.0, 0.0)])
            .expect("valid track");
        assert_eq!(track.point_at(12.5), (12.5, 0.0));
        assert_eq!(track.point_at(15.0), (15.0, 0.0));
    }

    #[test]
    fn needs_two_samples() {
        assert_eq!(Track::new(10.0, 0.0, vec![(0.0, 0.0)]), None);
    }

    #[test]
    fn finds_the_nearest_sample_after_a_length() {
        let track = straight();
        assert_eq!(track.nearest(0.0, (42.0, 5.0), squared), 40.0);
        assert_eq!(track.nearest(60.0, (42.0, 5.0), squared), 60.0);
    }

    #[test]
    fn interpolates_the_marble_between_chapter_stops() {
        let stops = Stops {
            chapters: vec![0.0, 10.0, 30.0],
            ticks: vec![12.0, 20.0],
        };
        assert_eq!(stops.length_at(0.5), 5.0);
        assert_eq!(stops.length_at(1.5), 20.0);
        assert_eq!(stops.length_at(2.0), 30.0);
        assert_eq!(stops.length_at(9.0), 30.0);
        assert_eq!(stops.ticks_passed(19.5), 2);
        assert_eq!(stops.ticks_passed(10.0), 0);
    }

    #[test]
    fn progress_follows_the_chapter_under_the_focus_line() {
        let chapters = [(0.0, 100.0), (100.0, 100.0), (200.0, 100.0)];
        assert_eq!(progress(&chapters, 50.0), 0.0);
        assert_eq!(progress(&chapters, 150.0), 1.0);
        assert_eq!(progress(&chapters, 175.0), 1.25);
        assert_eq!(progress(&chapters, 900.0), 2.0);
        assert_eq!(progress(&chapters, -10.0), 0.0);
    }

    #[test]
    fn the_schema_shows_around_the_domain_chapter() {
        assert_eq!(step(2.6), 3);
        assert!(shows_schema(3.0));
        assert!(!shows_schema(2.4));
        assert!(!shows_schema(3.6));
    }
}
