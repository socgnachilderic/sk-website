//! What a combobox does, apart from how it is drawn: unrolling its list
//! under the field or over it, moving through the suggestions with the
//! arrows, picking with Enter, closing with Escape.

use leptos::html::{Input, Ul};
use leptos::prelude::*;

use super::Choice;
use super::list::option_id;
use crate::shared::browser;

/// About how tall the list is, to tell whether it fits under the field.
const LIST_HEIGHT: f64 = 300.0;

/// The key `active` moves to by an arrow, among `keys`.
fn step(keys: &[String], active: Option<&str>, down: bool) -> Option<String> {
    let count = keys.len();

    if count == 0 {
        return None;
    }

    let at = active.and_then(|active| keys.iter().position(|key| key == active));

    let next = match (at, down) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(index), true) => (index + 1) % count,
        (Some(index), false) => (index + count - 1) % count,
    };

    keys.get(next).cloned()
}

/// The state of a combobox and what moves it.
#[derive(Clone, Copy)]
pub(super) struct Machine {
    pub(super) id: &'static str,
    pub(super) inline: bool,
    pub(super) query: RwSignal<String>,
    pub(super) choices: Signal<Vec<Choice>>,
    pub(super) picked: RwSignal<Option<Choice>>,
    pub(super) open: RwSignal<bool>,
    pub(super) above: RwSignal<bool>,
    pub(super) active: RwSignal<Option<String>>,
    pub(super) field: NodeRef<Input>,
    pub(super) list: NodeRef<Ul>,
    pub(super) on_escape: Option<Callback<()>>,
}

impl Machine {
    /// Scrolls the list to the row `key`, once drawn.
    fn reveal(self, key: String) {
        request_animation_frame(move || {
            if let Some(list) = self.list.get_untracked()
                && let Some(row) = document().get_element_by_id(&option_id(self.id, &key))
            {
                browser::keep_in_view(&list, &row);
            }
        });
    }

    /// Opens the list where it fits, showing the choice picked.
    pub(super) fn unroll(self) {
        if !self.inline {
            self.above.set(
                self.field
                    .get_untracked()
                    .is_some_and(|field| browser::opens_above(&field, LIST_HEIGHT)),
            );
        }

        self.open.set(true);
        let picked = self
            .picked
            .with_untracked(|picked| picked.as_ref().map(|choice| choice.key.clone()));

        if let Some(key) = picked {
            self.reveal(key);
        }
    }

    pub(super) fn pick(self, choice: Choice) {
        self.query.set(if self.inline {
            String::new()
        } else {
            choice.label.clone()
        });
        self.picked.set(Some(choice));
        self.active.set(None);

        if !self.inline {
            self.open.set(false);
        }
    }

    /// What is typed: a new search, which forgets the choice picked.
    pub(super) fn typed(self, text: String) {
        self.query.set(text);

        if !self.inline {
            self.picked.set(None);
        }

        self.active.set(None);
        self.open.set(true);
    }

    pub(super) fn keydown(self, event: &leptos::ev::KeyboardEvent) {
        match event.key().as_str() {
            key @ ("ArrowDown" | "ArrowUp") => {
                event.prevent_default();

                if !self.open.get_untracked() {
                    self.unroll();
                }

                let keys = self.choices.with_untracked(|all| {
                    all.iter()
                        .map(|choice| choice.key.clone())
                        .collect::<Vec<_>>()
                });
                let next = step(
                    &keys,
                    self.active.get_untracked().as_deref(),
                    key == "ArrowDown",
                );

                if let Some(next) = next.clone() {
                    self.reveal(next);
                }

                self.active.set(next);
            }
            "Enter" if self.open.get_untracked() => {
                let in_hand = self.active.get_untracked();
                let choice = self.choices.with_untracked(|all| {
                    all.iter()
                        .find(|choice| Some(&choice.key) == in_hand.as_ref())
                        .cloned()
                });

                if let Some(choice) = choice {
                    event.prevent_default();
                    self.pick(choice);
                }
            }
            "Escape" => {
                if let Some(escape) = self.on_escape {
                    event.prevent_default();
                    escape.run(());
                } else if self.open.get_untracked() {
                    event.prevent_default();
                    self.open.set(false);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_wrap_around_the_list() {
        let keys = ["a", "b", "c"].map(String::from);
        assert_eq!(step(&keys, None, true).as_deref(), Some("a"));
        assert_eq!(step(&keys, None, false).as_deref(), Some("c"));
        assert_eq!(step(&keys, Some("c"), true).as_deref(), Some("a"));
        assert_eq!(step(&keys, Some("a"), false).as_deref(), Some("c"));
        assert_eq!(step(&[], None, true), None);
    }
}
