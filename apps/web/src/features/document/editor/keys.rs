//! The keyboard: the editor is used without a mouse. Enter cuts a block,
//! Backspace at its start joins it to the one before, the arrows cross from
//! block to block, Alt+Shift+arrows move it; Ctrl (⌘) with B, I, E and K
//! sets bold, italic, code and links, Ctrl+/ opens the block menu.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlTextAreaElement, KeyboardEvent};

use super::dom;
use super::menu;
use super::model::{TextKind, inline_html, link_at, split, text_len, toggle_code};
use super::state::{Editing, Linking, Menu, Turn};

fn element_of(event: &KeyboardEvent) -> Option<Element> {
    event.current_target()?.dyn_into::<Element>().ok()
}

/// Rewrites the text block `id` on the page and in the editor's blocks.
fn rewrite(editing: Editing, id: u32, element: &Element, inlines: Vec<sk_document::Inline>) {
    element.set_inner_html(&inline_html(&inlines));
    editing.keep_inlines(id, inlines);
}

/// Turns the selection of the text block `id` into code, or back.
pub(super) fn code(editing: Editing, id: u32) {
    let Some(element) = dom::block_element(id) else {
        return;
    };

    let Some((start, end)) = dom::selection_in(&element).filter(|(start, end)| start < end) else {
        return;
    };

    let inlines = toggle_code(&dom::read_inlines(&element), start, end);
    rewrite(editing, id, &element, inlines);
    dom::select_in(&element, start, end);
}

/// Opens the link dialog over the selection of the text block `id`.
pub(super) fn start_link(editing: Editing, id: u32) {
    let Some(element) = dom::block_element(id) else {
        return;
    };

    let Some((start, end)) = dom::selection_in(&element) else {
        return;
    };

    let href = link_at(&dom::read_inlines(&element), start).unwrap_or_default();
    editing.linking.set(Some(Linking {
        block: id,
        start,
        end,
        href,
    }));
}

/// Opens the block menu under the block `id`.
pub(super) fn open_menu(editing: Editing, id: u32) {
    let Some(element) = dom::block_element(id) else {
        return;
    };

    let top = element
        .closest(".block-editor")
        .ok()
        .flatten()
        .map_or(0.0, |editor| {
            dom::top_within(&element, &editor) + f64::from(element.client_height())
        });
    editing.menu.set(Some(Menu {
        block: id,
        query: String::new(),
        typed: false,
        chosen: 0,
        top,
    }));
}

/// Keys the block menu takes while it is open on block `id`. Answers
/// whether it took the key.
fn menu_key(editing: Editing, id: u32, kind: Option<TextKind>, event: &KeyboardEvent) -> bool {
    let Some(open) = editing.menu.get_untracked().filter(|menu| menu.block == id) else {
        return false;
    };

    let count = menu::choices(kind, &open.query).len();

    match event.key().as_str() {
        "ArrowDown" | "ArrowUp" if count > 0 => {
            let down = event.key() == "ArrowDown";

            let chosen = if down {
                (open.chosen + 1) % count
            } else {
                (open.chosen + count - 1) % count
            };

            editing.menu.set(Some(Menu { chosen, ..open }));
        }
        "Enter" | "Tab" if count > 0 => menu::choose(editing, &open, kind, open.chosen),
        "Escape" => editing.menu.set(None),
        _ => return false,
    }

    event.prevent_default();
    true
}

/// Ctrl (⌘) with a key on a block of text; answers whether it was one.
fn modified_key(editing: Editing, id: u32, key: &str) -> bool {
    match key.to_lowercase().as_str() {
        "b" => dom::command("bold", None),
        "i" => dom::command("italic", None),
        "e" => code(editing, id),
        "k" => start_link(editing, id),
        "/" => open_menu(editing, id),
        _ => return false,
    }

    true
}

/// Ctrl (⌘) Z takes the last change back, whatever block it was made in;
/// with Shift, or Ctrl Y, makes it again. Answers whether it was one.
fn history_key(editing: Editing, event: &KeyboardEvent) -> bool {
    if !(event.ctrl_key() || event.meta_key()) || event.alt_key() {
        return false;
    }

    match event.key().to_lowercase().as_str() {
        "z" if event.shift_key() => editing.redo(),
        "z" => editing.undo(),
        "y" => editing.redo(),
        _ => return false,
    }

    event.prevent_default();
    true
}

/// Keys on a block of text.
pub(super) fn on_text_key(editing: Editing, id: u32, kind: TextKind, event: &KeyboardEvent) {
    let Some(element) = element_of(event) else {
        return;
    };

    if menu_key(editing, id, Some(kind), event) {
        return;
    }

    if history_key(editing, event) {
        return;
    }

    let key = event.key();

    if event.ctrl_key() || event.meta_key() {
        if modified_key(editing, id, &key) {
            event.prevent_default();
        }

        return;
    }

    if event.alt_key() && event.shift_key() && matches!(key.as_str(), "ArrowUp" | "ArrowDown") {
        event.prevent_default();
        let selection = dom::selection_in(&element).unwrap_or_default();
        editing.shift(id, if key == "ArrowUp" { -1 } else { 1 });
        editing.place(id, selection.0, selection.1);
        return;
    }

    let inlines = dom::read_inlines(&element);
    let length = text_len(&inlines);
    let selection = dom::selection_in(&element).unwrap_or((length, length));

    match key.as_str() {
        "Enter" => {
            event.prevent_default();

            if event.shift_key() {
                return;
            }

            let (before, _) = split(&inlines, selection.0);
            element.set_inner_html(&inline_html(&before));
            editing.split(id, &inlines, selection.0, selection.1);
        }
        "Backspace" if selection == (0, 0) => {
            event.prevent_default();

            if kind == TextKind::Paragraph {
                if let Some((kept, joined)) = editing.join_previous(id, &inlines)
                    && let Some(previous) = dom::block_element(kept)
                {
                    previous.set_inner_html(&inline_html(&joined));
                }
            } else {
                editing.turn(id, Turn::Text(TextKind::Paragraph), &inlines);
                editing.place(
                    editing
                        .caret
                        .get_untracked()
                        .map_or(id, |caret| caret.block),
                    0,
                    0,
                );
            }
        }
        "Delete" if selection == (length, length) => {
            let Some(next) = editing.neighbour(id, 1) else {
                return;
            };

            if next.text_kind().is_some() {
                event.prevent_default();

                if let Some((kept, joined)) = editing.join_previous(next.id, next.inlines()) {
                    debug_assert_eq!(kept, id);
                    element.set_inner_html(&inline_html(&joined));
                    editing.place(id, length, length);
                }
            }
        }
        "ArrowUp" | "ArrowLeft" => {
            let leave = if key == "ArrowUp" {
                dom::caret_on_edge(&element, true)
            } else {
                selection == (0, 0)
            };

            if leave && let Some(previous) = editing.neighbour(id, -1) {
                event.prevent_default();
                editing.place(previous.id, usize::MAX, usize::MAX);
            }
        }
        "ArrowDown" | "ArrowRight" => {
            let leave = if key == "ArrowDown" {
                dom::caret_on_edge(&element, false)
            } else {
                selection == (length, length)
            };

            if leave && let Some(next) = editing.neighbour(id, 1) {
                event.prevent_default();
                editing.place(next.id, 0, 0);
            }
        }
        _ => {}
    }
}

/// Keys on a code block: its text area keeps Enter and Tab for the code.
pub(super) fn on_code_key(editing: Editing, id: u32, event: &KeyboardEvent) {
    let Some(area) = event
        .current_target()
        .and_then(|target| target.dyn_into::<HtmlTextAreaElement>().ok())
    else {
        return;
    };

    if menu_key(editing, id, None, event) {
        return;
    }

    let value = area.value();
    let units = u32::try_from(value.encode_utf16().count()).unwrap_or(u32::MAX);
    let start = area.selection_start().ok().flatten().unwrap_or(0);
    let end = area.selection_end().ok().flatten().unwrap_or(0);
    let key = event.key();

    if (event.ctrl_key() || event.meta_key()) && key == "Enter" {
        event.prevent_default();
        editing.add_after(id, Vec::new());
        return;
    }

    if (event.ctrl_key() || event.meta_key()) && key == "/" {
        event.prevent_default();
        open_menu(editing, id);
        return;
    }

    if event.alt_key() && event.shift_key() && matches!(key.as_str(), "ArrowUp" | "ArrowDown") {
        event.prevent_default();
        editing.shift(id, if key == "ArrowUp" { -1 } else { 1 });
        editing.place(id, start as usize, end as usize);
        return;
    }

    match key.as_str() {
        "Backspace" if value.is_empty() => {
            event.prevent_default();
            editing.turn(id, Turn::Text(TextKind::Paragraph), &[]);
        }
        "ArrowUp" | "ArrowLeft" if start == 0 && end == 0 => {
            if let Some(previous) = editing.neighbour(id, -1) {
                event.prevent_default();
                editing.place(previous.id, usize::MAX, usize::MAX);
            }
        }
        "ArrowDown" | "ArrowRight" if start == units && end == units => {
            if let Some(next) = editing.neighbour(id, 1) {
                event.prevent_default();
                editing.place(next.id, 0, 0);
            } else if key == "ArrowDown" {
                event.prevent_default();
                editing.add_after(id, Vec::new());
            }
        }
        _ => {}
    }
}

/// Keys on a drawing: it is kept or removed whole.
pub(super) fn on_figure_key(editing: Editing, id: u32, event: &KeyboardEvent) {
    if menu_key(editing, id, None, event) || history_key(editing, event) {
        return;
    }

    let key = event.key();

    if event.alt_key() && event.shift_key() && matches!(key.as_str(), "ArrowUp" | "ArrowDown") {
        event.prevent_default();
        editing.shift(id, if key == "ArrowUp" { -1 } else { 1 });
        editing.place(id, 0, 0);
        return;
    }

    match key.as_str() {
        "Enter" => {
            event.prevent_default();
            editing.add_after(id, Vec::new());
        }
        "Backspace" | "Delete" => {
            event.prevent_default();
            editing.turn(id, Turn::Remove, &[]);
        }
        "ArrowUp" | "ArrowLeft" => {
            if let Some(previous) = editing.neighbour(id, -1) {
                event.prevent_default();
                editing.place(previous.id, usize::MAX, usize::MAX);
            }
        }
        "ArrowDown" | "ArrowRight" => {
            if let Some(next) = editing.neighbour(id, 1) {
                event.prevent_default();
                editing.place(next.id, 0, 0);
            }
        }
        _ => {}
    }
}

/// Keys in a field of a block: Enter goes on writing after the block, the
/// arrows leave it, Backspace in a blank block makes it a paragraph again.
/// A field of several `lines` keeps Enter and the arrows for its text.
pub(super) fn on_field_key(
    editing: Editing,
    id: u32,
    lines: bool,
    blank: bool,
    event: &KeyboardEvent,
) {
    if event.is_composing() || menu_key(editing, id, None, event) {
        return;
    }

    let key = event.key();
    let command = event.ctrl_key() || event.meta_key();

    if command && key == "/" {
        event.prevent_default();
        open_menu(editing, id);
        return;
    }

    if event.alt_key() && event.shift_key() && matches!(key.as_str(), "ArrowUp" | "ArrowDown") {
        event.prevent_default();
        editing.shift(id, if key == "ArrowUp" { -1 } else { 1 });
        editing.place(id, 0, 0);
        return;
    }

    match key.as_str() {
        "Enter" if !lines || command => {
            event.prevent_default();
            editing.add_after(id, Vec::new());
        }
        "Backspace" if blank => {
            event.prevent_default();
            editing.turn(id, Turn::Text(TextKind::Paragraph), &[]);
        }
        "ArrowUp" if !lines => {
            if let Some(previous) = editing.neighbour(id, -1) {
                event.prevent_default();
                editing.place(previous.id, usize::MAX, usize::MAX);
            }
        }
        "ArrowDown" if !lines => {
            if let Some(next) = editing.neighbour(id, 1) {
                event.prevent_default();
                editing.place(next.id, 0, 0);
            }
        }
        _ => {}
    }
}
