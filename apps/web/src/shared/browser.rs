//! Browser services used by effects and event handlers: media queries,
//! timers, the console, visibility and SVG geometry.
//!
//! Effects and event handlers only run in the browser. The server build,
//! which has no browser API to call, gets inert stand-ins with the same
//! signatures, so components need no `cfg` of their own.

pub(crate) use imp::*;

/// Whether the visitor asked the system to reduce motion.
pub(crate) fn reduced_motion() -> bool {
    media_matches("(prefers-reduced-motion: reduce)")
}

/// Whether the main pointer is precise (a mouse rather than a finger).
pub(crate) fn fine_pointer() -> bool {
    media_matches("(pointer: fine)")
}

/// A point in page pixels or in drawing units.
pub(crate) type Point = (f64, f64);

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::prelude::*;
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::{self, Element, js_sys};

    use super::Point;

    /// Where an element sits in the viewport: `(left, top, width, height)`.
    pub(crate) fn bounds(element: &Element) -> (f64, f64, f64, f64) {
        let rect = element.get_bounding_client_rect();
        (rect.left(), rect.top(), rect.width(), rect.height())
    }

    pub(crate) fn media_matches(query: &str) -> bool {
        window()
            .match_media(query)
            .ok()
            .flatten()
            .is_some_and(|list| list.matches())
    }

    /// Resolves after `milliseconds`.
    pub(crate) async fn sleep(milliseconds: u32) {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            let delay = i32::try_from(milliseconds).unwrap_or(i32::MAX);
            _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, delay);
        });
        _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    }

    /// A number in `[0, 1)`.
    pub(crate) fn random() -> f64 {
        js_sys::Math::random()
    }

    /// Logs a styled message: the logo, a title, then the body.
    pub(crate) fn log_greeting(logo: &str, title: &str, body: &str) {
        let message = format!("%c{logo}%c\n{title}\n%c{body}");
        web_sys::console::log_4(
            &message.into(),
            &"color:#D7261E;font:700 14px/1.1 monospace".into(),
            &"font:700 16px/1.6 sans-serif".into(),
            &"font:400 12px/1.7 sans-serif;color:#55534E".into(),
        );
    }

    /// The length of an SVG path, and points along it: one every `spacing`
    /// drawing units, then its end.
    pub(crate) fn sample_path(path: &Element, spacing: f64) -> (f64, Vec<Point>) {
        let Some(geometry) = path.dyn_ref::<web_sys::SvgGeometryElement>() else {
            return (0.0, Vec::new());
        };

        let total = f64::from(geometry.get_total_length());
        let mut points = Vec::new();
        let mut length: f64 = 0.0;

        loop {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "SVG lengths are single-precision floats"
            )]
            if let Ok(point) = geometry.get_point_at_length(length.min(total) as f32) {
                points.push((f64::from(point.x()), f64::from(point.y())));
            }

            if length >= total {
                return (total, points);
            }

            length += spacing;
        }
    }

    /// Adds or removes a class on the `<html>` element.
    pub(crate) fn set_root_class(name: &str, on: bool) {
        if let Some(root) = document().document_element() {
            _ = root.class_list().toggle_with_force(name, on);
        }
    }

    pub(crate) fn has_root_class(name: &str) -> bool {
        document()
            .document_element()
            .is_some_and(|root| root.class_list().contains(name))
    }

    /// A `data-*` attribute of `<html>`, set before the first paint.
    pub(crate) fn root_data(name: &str) -> Option<String> {
        document()
            .document_element()
            .and_then(|root| root.get_attribute(&format!("data-{name}")))
    }

    /// Sets a `data-*` attribute of `<html>` and keeps it for the next visit.
    pub(crate) fn keep_root_data(name: &str, value: &str) {
        if let Some(root) = document().document_element() {
            _ = root.set_attribute(&format!("data-{name}"), value);
        }

        if let Ok(Some(storage)) = window().local_storage() {
            _ = storage.set_item(name, value);
        }
    }

    pub(crate) fn document_title() -> String {
        document().title()
    }

    pub(crate) fn set_document_title(title: &str) {
        document().set_title(title);
    }

    /// Whether the page is in a tab nobody is looking at.
    pub(crate) fn is_hidden() -> bool {
        document().hidden()
    }

    /// Loads `path` as a new page, rendered by the server.
    pub(crate) fn go_to(path: &str) {
        _ = window().location().set_href(path);
    }

    /// Opens the browser's print dialog.
    pub(crate) fn print() {
        _ = window().print();
    }

    /// The page's address without its fragment.
    pub(crate) fn page_address() -> String {
        let location = window().location();
        let origin = location.origin().unwrap_or_default();
        let path = location.pathname().unwrap_or_default();
        format!("{origin}{path}")
    }

    /// Pixels scrolled from the top, and the most that can be.
    pub(crate) fn scroll() -> (f64, f64) {
        let window = window();
        let scrolled = window.scroll_y().unwrap_or_default();
        let viewport = window
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
            .unwrap_or_default();
        let page = document()
            .document_element()
            .map_or(0.0, |root| f64::from(root.scroll_height()));
        (scrolled, (page - viewport).max(0.0))
    }

    pub(crate) fn viewport_height() -> f64 {
        window()
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
            .unwrap_or_default()
    }
    /// Whether a panel `needed` pixels high, unrolled under `anchor`, would
    /// fit better above it: too little room below, more above.
    pub(crate) fn opens_above(anchor: &Element, needed: f64) -> bool {
        let rect = anchor.get_bounding_client_rect();
        let below = viewport_height() - rect.bottom();
        below < needed && rect.top() > below
    }

    /// Scrolls `list` just enough for `item`, one of its rows, to be seen.
    pub(crate) fn keep_in_view(list: &Element, item: &Element) {
        let (frame, row) = (
            list.get_bounding_client_rect(),
            item.get_bounding_client_rect(),
        );
        let scrolled = f64::from(list.scroll_top());

        let shift = if row.top() < frame.top() {
            row.top() - frame.top()
        } else if row.bottom() > frame.bottom() {
            row.bottom() - frame.bottom()
        } else {
            return;
        };

        #[allow(
            clippy::cast_possible_truncation,
            reason = "a scroll offset in pixels, far below the range of an i32"
        )]
        list.set_scroll_top((scrolled + shift).round() as i32);
    }

    /// Clicks the first element matching `selector`, as the owner would.
    pub(crate) fn click(selector: &str) {
        if let Some(element) = find(selector) {
            element.click();
        }
    }

    /// Puts the cursor in the first element matching `selector`; whether
    /// there was one.
    pub(crate) fn focus(selector: &str) -> bool {
        find(selector).is_some_and(|element| element.focus().is_ok())
    }

    fn find(selector: &str) -> Option<web_sys::HtmlElement> {
        document()
            .query_selector(selector)
            .ok()
            .flatten()
            .and_then(|element| element.dyn_into().ok())
    }

    /// Whether the keyboard is typing into a field, where a shortcut key is
    /// a letter like any other.
    pub(crate) fn typing() -> bool {
        document().active_element().is_some_and(|element| {
            matches!(element.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
                || element.has_attribute("contenteditable")
        })
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    use leptos::web_sys::Element;

    use super::Point;

    pub(crate) fn bounds(_element: &Element) -> (f64, f64, f64, f64) {
        (0.0, 0.0, 0.0, 0.0)
    }

    pub(crate) fn opens_above(_anchor: &Element, _needed: f64) -> bool {
        false
    }

    pub(crate) fn keep_in_view(_list: &Element, _item: &Element) {}

    pub(crate) fn media_matches(_query: &str) -> bool {
        false
    }

    #[allow(clippy::unused_async, reason = "same signature as the browser's timer")]
    pub(crate) async fn sleep(_milliseconds: u32) {}

    pub(crate) fn random() -> f64 {
        0.5
    }

    pub(crate) fn log_greeting(_logo: &str, _title: &str, _body: &str) {}

    pub(crate) fn sample_path(_path: &Element, _spacing: f64) -> (f64, Vec<Point>) {
        (0.0, Vec::new())
    }

    pub(crate) fn set_root_class(_name: &str, _on: bool) {}

    pub(crate) fn has_root_class(_name: &str) -> bool {
        false
    }

    pub(crate) fn root_data(_name: &str) -> Option<String> {
        None
    }

    pub(crate) fn keep_root_data(_name: &str, _value: &str) {}

    pub(crate) fn document_title() -> String {
        String::new()
    }

    pub(crate) fn set_document_title(_title: &str) {}

    pub(crate) fn is_hidden() -> bool {
        false
    }

    pub(crate) fn go_to(_path: &str) {}

    pub(crate) fn print() {}

    pub(crate) fn page_address() -> String {
        String::new()
    }

    pub(crate) fn scroll() -> (f64, f64) {
        (0.0, 0.0)
    }

    pub(crate) fn viewport_height() -> f64 {
        0.0
    }

    pub(crate) fn click(_selector: &str) {}

    pub(crate) fn focus(_selector: &str) -> bool {
        false
    }

    pub(crate) fn typing() -> bool {
        false
    }
}
