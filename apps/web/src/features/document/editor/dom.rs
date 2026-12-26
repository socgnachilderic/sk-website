//! What the editor reads from and writes to the page: the text of a block
//! as inlines, where the caret stands, and commands the browser runs on the
//! selection. The server build gets inert stand-ins: event handlers only
//! run in the browser.

pub(super) use imp::*;

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::prelude::*;
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::{self, Element, Node};
    use sk_document::Inline;

    use crate::features::document::editor::model::normalized;

    const ELEMENT: u16 = 1;
    const TEXT: u16 = 3;

    fn children_of(node: &Node) -> Vec<Inline> {
        let list = node.child_nodes();
        (0..list.length())
            .filter_map(|index| list.item(index))
            .flat_map(|child| inline_of(&child))
            .collect()
    }

    /// The inlines a node of a block shows. Elements the browser adds while
    /// typing (`span`, `font`, `div`) give their children; `b` and `i`,
    /// which its bold and italic commands write, read as `strong` and `em`.
    fn inline_of(node: &Node) -> Vec<Inline> {
        match node.node_type() {
            TEXT => node
                .text_content()
                .map(|text| Inline::Text { text })
                .into_iter()
                .collect(),
            ELEMENT => {
                let name = node.node_name().to_ascii_lowercase();

                match name.as_str() {
                    "strong" | "b" => vec![Inline::Strong {
                        children: children_of(node),
                    }],
                    "em" | "i" => vec![Inline::Emphasis {
                        children: children_of(node),
                    }],
                    "code" => vec![Inline::Code {
                        text: node.text_content().unwrap_or_default(),
                    }],
                    "a" => {
                        let href = node
                            .dyn_ref::<Element>()
                            .and_then(|element| element.get_attribute("href"))
                            .unwrap_or_default();
                        vec![Inline::Link {
                            href,
                            children: children_of(node),
                        }]
                    }
                    "br" => Vec::new(),
                    _ => children_of(node),
                }
            }
            _ => Vec::new(),
        }
    }

    /// The text of a block with its emphasis and links, as the page shows it.
    pub(crate) fn read_inlines(element: &Element) -> Vec<Inline> {
        normalized(children_of(element))
    }

    /// The text of a block, without its emphasis.
    pub(crate) fn read_text(element: &Element) -> String {
        element.text_content().unwrap_or_default()
    }

    fn selection() -> Option<web_sys::Selection> {
        window().get_selection().ok().flatten()
    }

    /// Characters from the start of `element` to `node` at `offset`.
    fn chars_before(element: &Element, node: &Node, offset: u32) -> Option<usize> {
        let range = document().create_range().ok()?;
        range.select_node_contents(element).ok()?;
        range.set_end(node, offset).ok()?;
        Some(String::from(range.to_string()).chars().count())
    }

    /// The selection inside `element`, in characters from its start:
    /// `(start, end)`, equal when it is a caret.
    pub(crate) fn selection_in(element: &Element) -> Option<(usize, usize)> {
        let selection = selection()?;

        if selection.range_count() == 0 {
            return None;
        }

        let range = selection.get_range_at(0).ok()?;
        let container: &Node = element.as_ref();

        if !container.contains(Some(&range.start_container().ok()?)) {
            return None;
        }

        let start = chars_before(
            element,
            &range.start_container().ok()?,
            range.start_offset().ok()?,
        )?;
        let end = chars_before(
            element,
            &range.end_container().ok()?,
            range.end_offset().ok()?,
        )?;
        Some((start, end))
    }

    /// Where `chars` characters into `element` fall: a text node and an
    /// offset in it (UTF-16 units, as the page counts), or the element.
    fn position(element: &Element, chars: usize) -> (Node, u32) {
        fn walk(node: &Node, left: &mut usize) -> Option<(Node, u32)> {
            if node.node_type() == TEXT {
                let text = node.text_content().unwrap_or_default();
                let count = text.chars().count();

                if *left <= count {
                    let units: usize = text.chars().take(*left).map(char::len_utf16).sum();
                    return Some((node.clone(), u32::try_from(units).unwrap_or(u32::MAX)));
                }

                *left -= count;
                return None;
            }

            let list = node.child_nodes();
            (0..list.length())
                .filter_map(|index| list.item(index))
                .find_map(|child| walk(&child, left))
        }
        let mut left = chars;
        let root: &Node = element.as_ref();
        walk(root, &mut left).unwrap_or_else(|| (root.clone(), root.child_nodes().length()))
    }

    /// Selects from `start` to `end` characters into `element`, focusing it.
    pub(crate) fn select_in(element: &Element, start: usize, end: usize) {
        if let Some(element) = element.dyn_ref::<web_sys::HtmlElement>() {
            _ = element.focus();
        }

        let (Some(selection), Ok(range)) = (selection(), document().create_range()) else {
            return;
        };

        let (start_node, start_offset) = position(element, start);
        let (end_node, end_offset) = position(element, end);

        if range.set_start(&start_node, start_offset).is_ok()
            && range.set_end(&end_node, end_offset).is_ok()
        {
            _ = selection.remove_all_ranges();
            _ = selection.add_range(&range);
        }
    }

    /// Puts the caret in block `element`, from `start` to `end` characters
    /// (past its end: at its end): in its text, its code, or on the drawing.
    pub(crate) fn focus_block(element: &Element, start: usize, end: usize) {
        if let Some(area) = element.dyn_ref::<web_sys::HtmlTextAreaElement>() {
            let value = area.value();
            let units = |chars: usize| -> u32 {
                let count: usize = value.chars().take(chars).map(char::len_utf16).sum();
                u32::try_from(count).unwrap_or(u32::MAX)
            };
            _ = area.focus();
            _ = area.set_selection_range(units(start), units(end));
        } else if element.get_attribute("contenteditable").is_some() {
            select_in(element, start, end);
        } else {
            // A block written in fields: the first of them.
            let field = element
                .query_selector("[data-first]")
                .ok()
                .flatten()
                .unwrap_or_else(|| element.clone());

            if let Some(field) = field.dyn_ref::<web_sys::HtmlElement>() {
                _ = field.focus();
            }
        }
    }

    /// Whether the caret stands on the first (`true`) or the last line of
    /// `element`, so the arrows may leave it.
    pub(crate) fn caret_on_edge(element: &Element, first: bool) -> bool {
        let Some(selection) = selection() else {
            return true;
        };

        let Ok(range) = selection.get_range_at(0) else {
            return true;
        };

        let caret = range.get_bounding_client_rect();
        let block = element.get_bounding_client_rect();

        // An empty line has no box: the caret is then on the only line.
        if caret.height() == 0.0 {
            return true;
        }

        if first {
            caret.top() - block.top() < caret.height() * 0.8
        } else {
            block.bottom() - caret.bottom() < caret.height() * 0.8
        }
    }

    /// Runs one of the browser's editing commands on the selection.
    pub(crate) fn command(name: &str, value: Option<&str>) {
        if let Some(document) = document().dyn_ref::<web_sys::HtmlDocument>() {
            _ = match value {
                Some(value) => document.exec_command_with_show_ui_and_value(name, false, value),
                None => document.exec_command(name),
            };
        }
    }

    /// Whether an input event comes from a paste or a drop.
    pub(crate) fn pasted(event: &web_sys::Event) -> bool {
        event.dyn_ref::<web_sys::InputEvent>().is_some_and(|event| {
            matches!(
                event.input_type().as_str(),
                "insertFromPaste" | "insertFromDrop"
            )
        })
    }

    /// The element of the block `id`, once it is on the page.
    pub(crate) fn block_element(id: u32) -> Option<Element> {
        document()
            .query_selector(&format!("[data-block=\"{id}\"]"))
            .ok()
            .flatten()
    }

    /// The vertical position of `element` within `container`, in pixels.
    pub(crate) fn top_within(element: &Element, container: &Element) -> f64 {
        element.get_bounding_client_rect().top() - container.get_bounding_client_rect().top()
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    use leptos::web_sys::{Element, Event};
    use sk_document::Inline;

    pub(crate) fn read_inlines(_element: &Element) -> Vec<Inline> {
        Vec::new()
    }

    pub(crate) fn read_text(_element: &Element) -> String {
        String::new()
    }

    pub(crate) fn selection_in(_element: &Element) -> Option<(usize, usize)> {
        None
    }

    pub(crate) fn select_in(_element: &Element, _start: usize, _end: usize) {}

    pub(crate) fn focus_block(_element: &Element, _start: usize, _end: usize) {}

    pub(crate) fn caret_on_edge(_element: &Element, _first: bool) -> bool {
        true
    }

    pub(crate) fn command(_name: &str, _value: Option<&str>) {}

    pub(crate) fn pasted(_event: &Event) -> bool {
        false
    }

    pub(crate) fn block_element(_id: u32) -> Option<Element> {
        None
    }

    pub(crate) fn top_within(_element: &Element, _container: &Element) -> f64 {
        0.0
    }
}
