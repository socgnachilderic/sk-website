use leptos::prelude::*;

/// The « skc » monogram: a monoline drawing whose vermilion marble sits on the
/// joint of the k. Strokes follow the text colour, the marble the accent.
/// `public/logo.svg` and `logo-dark.svg` (and their PNGs) are the same drawing
/// for other sites, in the colours of each theme: change them together.
#[component]
pub(crate) fn Logo() -> impl IntoView {
    view! {
        <svg class="logo-mark" viewBox="0 3 141 85" aria-hidden="true">
            <g
                fill="none"
                stroke="currentColor"
                stroke-width="11"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d="M26.06 40.42A11.5 11.5 0 0 0 5.5 47.5C5.5 61.5 28.5 56.5 28.5 70.5A11.5 11.5 0 0 1 7.94 77.58" />
                <path d="M46.5 9V82" />
                <path d="M58 60 77 36M58 60l22 22" />
                <path d="M134.85 42.55A22.5 22.5 0 1 0 134.85 75.46" />
            </g>
            <circle cx="58" cy="60" r="8" fill="var(--accent)" />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_logo_files_hold_the_same_drawing() {
        let drawing = include_str!("logo.rs");
        let files = [
            include_str!("../../../../public/logo.svg"),
            include_str!("../../../../public/logo-dark.svg"),
        ];

        for file in files {
            let strokes: Vec<_> = file
                .split("<path d=\"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .collect();
            assert_eq!(strokes.len(), 4);
            assert!(strokes.iter().all(|stroke| drawing.contains(stroke)));
        }
    }
}
