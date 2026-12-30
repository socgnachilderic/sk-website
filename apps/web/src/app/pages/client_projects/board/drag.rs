//! Dragging a task with the pointer: where it is, and where it would land.

use std::time::Duration;

use leptos::ev::PointerEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};

use super::desk::BoardDesk;
use crate::features::clients::{Column, TaskView};
use crate::shared::browser;

/// How far the pointer goes before a press becomes a drag, in pixels.
const LIFT: f64 = 6.0;
/// How near an edge the lanes, or the page, start to scroll, and by how
/// much each time.
const EDGE: f64 = 56.0;
const SCROLL: f64 = 10.0;
const EVERY: Duration = Duration::from_millis(24);

/// A task under the pointer.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Drag {
    pub(super) task: String,
    pub(super) title: String,
    from: (f64, f64),
    pub(super) x: f64,
    pub(super) y: f64,
    /// Whether it left its place: a press that does not move is a click.
    pub(super) lifted: bool,
    /// Where it would land: the column, and the place among the others.
    pub(super) over: Option<(Column, usize)>,
}

fn at(event: &PointerEvent) -> (f64, f64) {
    (f64::from(event.client_x()), f64::from(event.client_y()))
}

fn card(event: &PointerEvent) -> Option<Element> {
    event.current_target()?.dyn_into().ok()
}

/// The mouse takes a card anywhere; a finger, which also scrolls, takes it
/// by its handle.
pub(super) fn press(desk: BoardDesk, task: &TaskView, event: &PointerEvent) {
    let by_the_handle = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .is_some_and(|target| target.closest(".grip").is_ok_and(|grip| grip.is_some()));

    if event.button() != 0 || !(by_the_handle || event.pointer_type() == "mouse") {
        return;
    }

    let (x, y) = at(event);
    desk.drag.set(Some(Drag {
        task: task.id.clone(),
        title: task.title.clone(),
        from: (x, y),
        x,
        y,
        lifted: false,
        over: None,
    }));
}

pub(super) fn pull(desk: BoardDesk, event: &PointerEvent) {
    let Some(mut drag) = desk.drag.get_untracked() else {
        return;
    };

    let (x, y) = at(event);

    if !drag.lifted {
        if (x - drag.from.0).hypot(y - drag.from.1) < LIFT {
            return;
        }

        drag.lifted = true;

        // The card keeps the pointer from now on, wherever it goes.
        if let Some(card) = card(event) {
            _ = card.set_pointer_capture(event.pointer_id());
        }

        // A task held still near an edge goes on scrolling.
        let scrolling = set_interval_with_handle(move || hold(desk), EVERY).ok();
        desk.scrolling.set_value(scrolling);
    }

    (drag.x, drag.y) = (x, y);
    drag.over = landing(x, y, &drag.task).or(drag.over);
    desk.drag.set(Some(drag));
}

/// Scrolls toward the edge a task is held near, and sees what is under it
/// then.
fn hold(desk: BoardDesk) {
    let Some(Some(drag)) = desk.drag.try_get_untracked() else {
        return;
    };

    if scroll_near_an_edge(drag.x, drag.y) {
        let over = landing(drag.x, drag.y, &drag.task).or(drag.over);

        if over != drag.over {
            desk.drag.set(Some(Drag { over, ..drag }));
        }
    }
}

pub(super) fn stop_scrolling(desk: BoardDesk) {
    if let Some(Some(scrolling)) = desk.scrolling.try_update_value(Option::take) {
        scrolling.clear();
    }
}

/// Puts the task back where it was.
pub(super) fn drop_nowhere(desk: BoardDesk) {
    stop_scrolling(desk);
    desk.drag.set(None);
}

/// Puts the task where it was let go. Answers whether it was dragged, so
/// that the release is not read as a click.
pub(super) fn release(desk: BoardDesk) -> bool {
    let Some(drag) = desk.drag.get_untracked() else {
        return false;
    };

    drop_nowhere(desk);

    if let (true, Some((column, place))) = (drag.lifted, drag.over) {
        desk.move_to(drag.task, column, place);
    }

    drag.lifted
}

/// The column under the pointer, and how many of its other tasks are above.
fn landing(x: f64, y: f64, task: &str) -> Option<(Column, usize)> {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a place on the screen, within a few thousand pixels"
    )]
    let under = document().element_from_point(x as f32, y as f32)?;
    let lane = under.closest("[data-column]").ok()??;
    let column = Column::named(&lane.get_attribute("data-column")?)?;
    let cards = lane.query_selector_all("[data-task]").ok()?;
    let above = (0..cards.length())
        .filter_map(|at| cards.item(at)?.dyn_into::<Element>().ok())
        .filter(|card| card.get_attribute("data-task").as_deref() != Some(task))
        .filter(|card| {
            let (_, top, _, height) = browser::bounds(card);
            top + height / 2.0 < y
        })
        .count();
    Some((column, above))
}

/// Brings into sight what lies past the edge the pointer is near: the lanes
/// sideways, the page up and down. Answers whether anything had to scroll.
fn scroll_near_an_edge(x: f64, y: f64) -> bool {
    let toward = |at: f64, end: f64| {
        if at < EDGE {
            -SCROLL
        } else if at > end - EDGE {
            SCROLL
        } else {
            0.0
        }
    };
    let size = |size: Result<leptos::wasm_bindgen::JsValue, _>| {
        size.ok().and_then(|size| size.as_f64()).unwrap_or(f64::MAX)
    };
    let sideways = toward(x, size(window().inner_width()));

    if sideways != 0.0
        && let Ok(Some(lanes)) = document().query_selector(".lanes")
    {
        #[allow(clippy::cast_possible_truncation, reason = "a step of a few pixels")]
        lanes.set_scroll_left(lanes.scroll_left() + sideways as i32);
    }

    let down = toward(y, size(window().inner_height()));

    if down != 0.0 {
        window().scroll_by_with_x_and_y(0.0, down);
    }

    sideways != 0.0 || down != 0.0
}

/// Gives the focus back to a task's handle.
pub(super) fn focus_handle(task: &str) {
    if let Ok(Some(handle)) = document().query_selector(&format!("[data-task=\"{task}\"] .grip"))
        && let Ok(handle) = handle.dyn_into::<HtmlElement>()
    {
        _ = handle.focus();
    }
}
