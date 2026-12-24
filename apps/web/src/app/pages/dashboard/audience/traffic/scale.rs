//! The geometry of the traffic chart, in the units of its view box.

/// The view box.
pub(super) const WIDTH: f64 = 720.0;
pub(super) const HEIGHT: f64 = 222.0;
const LEFT: f64 = 34.0;
const RIGHT: f64 = 10.0;
const TOP: f64 = 12.0;
/// The baseline of the plot.
pub(super) const BASE: f64 = 172.0;
/// Where the dates sit.
pub(super) const DATES: f64 = 192.0;
/// The lane of the recruiters' readings.
pub(super) const LANE: f64 = 210.0;

/// The top of the scale: a round number of four even steps above `most`.
pub(super) fn top(most: u32) -> u32 {
    let raw = most.max(4).div_ceil(4);
    let mut power = 1;

    while power * 10 <= raw {
        power *= 10;
    }

    let step = [1, 2, 3, 5, 10]
        .into_iter()
        .map(|factor| factor * power)
        .find(|step| *step >= raw)
        .unwrap_or(10 * power);
    step * 4
}

/// The horizontal place of day `index` of `count`.
pub(super) fn x(index: usize, count: usize) -> f64 {
    if count < 2 {
        return (LEFT + WIDTH - RIGHT) / 2.0;
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "a period has at most a few hundred days"
    )]
    let share = index as f64 / (count - 1) as f64;
    LEFT + share * (WIDTH - LEFT - RIGHT)
}

/// The width given to each day, for its hover target.
pub(super) fn step(count: usize) -> f64 {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a period has at most a few hundred days"
    )]
    let days = count.max(2) as f64 - 1.0;
    (WIDTH - LEFT - RIGHT) / days
}

/// The vertical place of `value` on a scale up to `top`.
pub(super) fn y(value: f64, top: u32) -> f64 {
    BASE - value / f64::from(top.max(1)) * (BASE - TOP)
}

/// The left edge of the plot, where the scale's numbers end.
pub(super) const fn left() -> f64 {
    LEFT
}

/// The right edge of the plot.
pub(super) const fn right() -> f64 {
    WIDTH - RIGHT
}

/// The days whose date is written under the axis: all of a week, else the
/// first, the middle and the last.
pub(super) fn dated(count: usize) -> Vec<usize> {
    if count <= 8 {
        (0..count).collect()
    } else {
        vec![0, count / 2, count - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_ends_on_a_round_number() {
        assert_eq!(top(0), 4);
        assert_eq!(top(3), 4);
        assert_eq!(top(9), 12);
        assert_eq!(top(37), 40);
        assert_eq!(top(170), 200);
        assert_eq!(top(1_234), 2_000);
    }

    #[test]
    fn the_days_span_the_plot() {
        assert!((x(0, 30) - left()).abs() < f64::EPSILON);
        assert!((x(29, 30) - right()).abs() < f64::EPSILON);
        assert!((y(0.0, 40) - BASE).abs() < f64::EPSILON);
        assert_eq!(dated(7).len(), 7);
        assert_eq!(dated(30), [0, 15, 29]);
    }
}
