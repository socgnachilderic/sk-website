//! Rows ticked for an action on several at once. A selection holds rows of
//! the page shown only: it is emptied when the list asks for another page,
//! filter, order or text, so an action never reaches a row out of sight.

use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Checkbox;

/// The rows ticked, among those the page shows.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Selection {
    ticked: RwSignal<Vec<String>>,
    shown: RwSignal<Vec<String>>,
}

impl Selection {
    pub(crate) fn new() -> Self {
        Self {
            ticked: RwSignal::new(Vec::new()),
            shown: RwSignal::new(Vec::new()),
        }
    }

    /// The page now shows `rows`: what was ticked is let go.
    pub(crate) fn show(self, rows: Vec<String>) {
        if self.shown.with_untracked(|shown| *shown != rows) {
            self.shown.set(rows);
        }

        self.clear();
    }

    pub(crate) fn clear(self) {
        if self.ticked.with_untracked(|ticked| !ticked.is_empty()) {
            self.ticked.set(Vec::new());
        }
    }

    /// The rows ticked, in the order they were.
    pub(crate) fn ticked(self) -> Vec<String> {
        self.ticked.get_untracked()
    }

    pub(crate) fn count(self) -> usize {
        self.ticked.with(Vec::len)
    }

    fn has(self, id: &str) -> bool {
        self.ticked
            .with(|ticked| ticked.iter().any(|row| row == id))
    }

    fn set(self, id: &str, on: bool) {
        self.ticked.update(|ticked| {
            ticked.retain(|row| row != id);

            if on {
                ticked.push(id.to_owned());
            }
        });
    }
}

/// How much of `shown` is ticked: none, some or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Share {
    None,
    Some,
    All,
}

fn share(ticked: &[String], shown: &[String]) -> Share {
    let count = shown.iter().filter(|row| ticked.contains(row)).count();

    match count {
        0 => Share::None,
        _ if count == shown.len() => Share::All,
        _ => Share::Some,
    }
}

/// The box heading the column: ticks the whole page, or lets it go when
/// all of it is ticked.
#[component]
pub(crate) fn PickPage(selection: Selection) -> impl IntoView {
    let i18n = use_i18n();
    let share = move || {
        selection
            .ticked
            .with(|ticked| selection.shown.with(|shown| share(ticked, shown)))
    };
    view! {
        <th scope="col" class="pick">
            <Checkbox
                checked=move || share() == Share::All
                mixed=move || share() == Share::Some
                label=move || t_string!(i18n, admin.select_page).to_owned()
                changed=move |_| {
                    let all = untrack(share) == Share::All;
                    selection
                        .ticked
                        .set(if all { Vec::new() } else { selection.shown.get_untracked() });
                }
            />
        </th>
    }
}

/// The box of one row.
#[component]
pub(crate) fn PickRow(selection: Selection, id: String, name: String) -> impl IntoView {
    let i18n = use_i18n();
    let ticked = {
        let id = id.clone();
        move || selection.has(&id)
    };
    view! {
        <td class="pick">
            <Checkbox
                checked=ticked
                mixed=|| false
                label=move || t_string!(i18n, admin.select_row, name = &name).to_string()
                changed=move |on| selection.set(&id, on)
            />
        </td>
    }
}

/// While rows are ticked, takes the toolbar's place: how many, the actions
/// given as children, and a way to let them go.
#[component]
pub(crate) fn SelectionBar(selection: Selection, children: ChildrenFn) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Show when=move || { selection.count() > 0 }>
            <div class="selection-bar" role="region" aria-label=move || t_string!(i18n, admin.selected, count = selection.count()).to_string()>
                <span class="count" aria-live="polite">
                    {move || t_string!(i18n, admin.selected, count = selection.count()).to_string()}
                </span>
                {children()}
                <button class="btn btn-sm btn-line" type="button" on:click=move |_| selection.clear()>
                    {move || t_string!(i18n, admin.clear_selection)}
                </button>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::{Share, share};

    fn rows(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn the_page_box_tells_none_some_or_all() {
        let shown = rows(&["a", "b"]);

        assert_eq!(share(&[], &shown), Share::None);
        assert_eq!(share(&rows(&["b"]), &shown), Share::Some);
        assert_eq!(share(&rows(&["b", "a"]), &shown), Share::All);
        assert_eq!(share(&[], &[]), Share::None);
    }
}
