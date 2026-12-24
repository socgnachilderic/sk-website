//! The keyboard's place on the sheet: the cell in hand takes the focus once
//! it is drawn.

use leptos::html::Div;
use leptos::prelude::*;

/// Puts the focus on the cell `key` of `grid` (its `data-cell`), once drawn.
pub(super) fn focus_cell(grid: NodeRef<Div>, key: String) {
    #[cfg(feature = "hydrate")]
    request_animation_frame(move || {
        use wasm_bindgen::JsCast;
        let selector = format!("[data-cell=\"{key}\"]");

        if let Some(cell) = grid
            .get_untracked()
            .and_then(|grid| grid.query_selector(&selector).ok().flatten())
            .and_then(|cell| cell.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = cell.focus();
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = (grid, key);
}
