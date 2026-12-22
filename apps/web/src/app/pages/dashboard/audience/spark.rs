use leptos::prelude::*;

/// Width and height of a sparkline, in its own units.
const WIDTH: f64 = 92.0;
const HEIGHT: f64 = 36.0;

/// The points of a sparkline over `values`, from left to right, the
/// highest value at the top; flat at the bottom when all are zero.
pub(super) fn points(values: &[f64]) -> String {
    let top = values.iter().copied().fold(0.0_f64, f64::max).max(1.0);
    #[allow(
        clippy::cast_precision_loss,
        reason = "a period has at most a few hundred days"
    )]
    let step = WIDTH / (values.len().max(2) - 1) as f64;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            #[allow(
                clippy::cast_precision_loss,
                reason = "a period has at most a few hundred days"
            )]
            let x = index as f64 * step;
            let y = HEIGHT - 2.0 - value / top * (HEIGHT - 4.0);
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A thin line of the period's days, beside a figure; decorative, since the
/// figure and the charts below tell the same.
#[component]
pub(super) fn Spark(
    #[prop(into)] values: Signal<Vec<f64>>,
    #[prop(optional)] accent: bool,
) -> impl IntoView {
    view! {
        <svg class="spark" class:accent=accent viewBox="0 0 92 36" aria-hidden="true">
            <polyline points=move || points(&values.get()) />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sparkline_spans_its_box() {
        assert_eq!(points(&[0.0, 2.0, 1.0]), "0.0,34.0 46.0,2.0 92.0,18.0");
        assert_eq!(points(&[0.0, 0.0]), "0.0,34.0 92.0,34.0");
    }
}
