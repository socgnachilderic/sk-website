//! The block menu: what a block may become, typed after `/` or opened by
//! Ctrl+/; the arrows choose, Enter applies, Escape closes.

use leptos::prelude::*;
use sk_document::Tone;
use sk_kernel::{Visibility, search_key};

use super::dom;
use super::fields::FieldKind;
use super::model::{TextKind, inline_html, split};
use super::state::{Editing, Menu, Turn};
use crate::i18n::{Locale, td_string, use_i18n};

/// One entry of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Choice {
    pub(super) turn: Turn,
    /// What typing it in Markdown does the same, if anything.
    pub(super) hint: &'static str,
}

impl Choice {
    fn label(self, locale: Locale) -> &'static str {
        match self.turn {
            Turn::Text(TextKind::Paragraph) => td_string!(locale, editor.blocks.paragraph),
            Turn::Text(TextKind::Heading { level: 2, .. }) => {
                td_string!(locale, editor.blocks.heading)
            }
            Turn::Text(TextKind::Heading { .. }) => td_string!(locale, editor.blocks.subheading),
            Turn::Text(TextKind::Item { ordered: false }) => {
                td_string!(locale, editor.blocks.bullets)
            }
            Turn::Text(TextKind::Item { ordered: true }) => {
                td_string!(locale, editor.blocks.numbers)
            }
            Turn::Text(TextKind::Quote) => td_string!(locale, editor.blocks.quote),
            Turn::Text(TextKind::Callout(Tone::Note)) => td_string!(locale, editor.blocks.note),
            Turn::Text(TextKind::Callout(Tone::Warning)) => {
                td_string!(locale, editor.blocks.warning)
            }
            Turn::Text(TextKind::Callout(Tone::Exercise)) => {
                td_string!(locale, editor.blocks.exercise)
            }
            Turn::Fields(kind) => kind.label(locale),
            Turn::Code => td_string!(locale, editor.blocks.code),
            Turn::Image => td_string!(locale, editor.blocks.image),
            Turn::Kept(Visibility::Public) => td_string!(locale, editor.blocks.kept_public),
            Turn::Kept(Visibility::Restricted) => td_string!(locale, editor.blocks.kept_restricted),
            Turn::Kept(Visibility::Private) => td_string!(locale, editor.blocks.kept_private),
            Turn::Remove => td_string!(locale, editor.blocks.remove),
        }
    }
}

const fn heading(level: u8) -> Turn {
    Turn::Text(TextKind::Heading {
        level,
        visibility: Visibility::Public,
    })
}

/// The entries for a block of `kind` (`None`: code or a drawing), those
/// matching `query` in either language.
pub(super) fn choices(kind: Option<TextKind>, query: &str) -> Vec<Choice> {
    let mut all = vec![
        Choice {
            turn: Turn::Text(TextKind::Paragraph),
            hint: "",
        },
        Choice {
            turn: heading(2),
            hint: "#",
        },
        Choice {
            turn: heading(3),
            hint: "##",
        },
        Choice {
            turn: Turn::Text(TextKind::Item { ordered: false }),
            hint: "-",
        },
        Choice {
            turn: Turn::Text(TextKind::Item { ordered: true }),
            hint: "1.",
        },
        Choice {
            turn: Turn::Text(TextKind::Quote),
            hint: ">",
        },
        Choice {
            turn: Turn::Code,
            hint: "```",
        },
        Choice {
            turn: Turn::Image,
            hint: "",
        },
    ];

    all.extend(Tone::ALL.map(|tone| Choice {
        turn: Turn::Text(TextKind::Callout(tone)),
        hint: "",
    }));
    all.extend(FieldKind::ALL.map(|kind| Choice {
        turn: Turn::Fields(kind),
        hint: if kind == FieldKind::Formula { "$$" } else { "" },
    }));

    if let Some(TextKind::Heading { level: 2, .. }) = kind {
        all.extend(
            [
                Visibility::Public,
                Visibility::Restricted,
                Visibility::Private,
            ]
            .map(|visibility| Choice {
                turn: Turn::Kept(visibility),
                hint: "",
            }),
        );
    }

    all.push(Choice {
        turn: Turn::Remove,
        hint: "",
    });
    let query = search_key(query);
    all.into_iter()
        .filter(|choice| {
            query.is_empty()
                || Locale::ALL
                    .into_iter()
                    .any(|locale| search_key(choice.label(locale)).contains(&query))
        })
        .collect()
}

/// Applies entry `index` of the open menu to its block.
pub(super) fn choose(editing: Editing, menu: &Menu, kind: Option<TextKind>, index: usize) {
    editing.menu.set(None);

    let Some(choice) = choices(kind, &menu.query).get(index).copied() else {
        return;
    };

    let inlines = dom::block_element(menu.block)
        .filter(|_| kind.is_some())
        .map(|element| dom::read_inlines(&element))
        .unwrap_or_default();

    // What was typed to open the menu goes: `/` and the query.
    let inlines = if menu.typed {
        split(&inlines, 1 + menu.query.chars().count()).1
    } else {
        inlines
    };

    if matches!(choice.turn, Turn::Image | Turn::Fields(_)) {
        if menu.typed {
            if let Some(element) = dom::block_element(menu.block) {
                element.set_inner_html(&inline_html(&inlines));
            }

            editing.keep_inlines(menu.block, inlines.clone());
        }

        if choice.turn == Turn::Image {
            editing.pick_image(menu.block);
            return;
        }
    }

    editing.turn(menu.block, choice.turn, &inlines);
}

/// The open menu, under its block.
#[component]
pub(super) fn BlockMenu() -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    move || {
        let menu = editing.menu.get()?;
        let kind = editing
            .block(menu.block)
            .and_then(|block| block.text_kind());
        let found = choices(kind, &menu.query);
        let empty = found.is_empty();
        let options = found
            .into_iter()
            .enumerate()
            .map(|(index, choice)| {
                let menu = menu.clone();
                let chosen = index == menu.chosen;
                view! {
                    <li
                        role="option"
                        id=format!("block-choice-{index}")
                        aria-selected=chosen.to_string()
                        class:danger=choice.turn == Turn::Remove
                        // The text keeps the focus and the selection.
                        on:mousedown=move |event| {
                            event.prevent_default();
                            choose(editing, &menu, kind, index);
                        }
                    >
                        <span>{move || choice.label(i18n.get_locale())}</span>
                        {(!choice.hint.is_empty()).then(|| view! { <kbd>{choice.hint}</kbd> })}
                    </li>
                }
            })
            .collect_view();
        Some(view! {
            <div class="block-menu" style=format!("top: {}px", menu.top)>
                <ul
                    role="listbox"
                    aria-label=move || td_string!(i18n.get_locale(), editor.menu_label)
                    aria-activedescendant=format!("block-choice-{}", menu.chosen)
                >
                    {options}
                </ul>
                {empty.then(|| view! { <p class="block-menu-empty">{move || td_string!(i18n.get_locale(), editor.menu_empty)}</p> })}
            </div>
        })
    }
}
