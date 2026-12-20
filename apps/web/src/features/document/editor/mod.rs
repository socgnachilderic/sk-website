//! The block editor: a document written in place, each block drawn with the
//! elements and the `.prose` sheet of the published page, so what the owner
//! sees is what readers will get. Markdown habits start blocks (`#`, `-`,
//! `1.`, `>`, ```` ``` ````), `/` opens the block menu, and every action has
//! a key. The page owns saving: it watches [`Editing::edits`] and writes
//! [`Editing::document`].

mod block;
mod dom;
mod keys;
mod link;
mod menu;
pub(crate) mod model;
mod state;
mod toolbar;

use leptos::html::Div;
use leptos::prelude::*;

use self::block::BlockView;
use self::link::LinkDialog;
use self::menu::BlockMenu;
pub(crate) use self::state::Editing;
use self::toolbar::Toolbar;
use crate::i18n::{t_string, use_i18n};

/// The editor over `editing`, which the page creates and keeps.
#[component]
pub(crate) fn BlockEditor(editing: Editing) -> impl IntoView {
    let i18n = use_i18n();
    provide_context(editing);
    let container = NodeRef::<Div>::new();
    // Once the blocks are drawn, the caret goes where the last action said.
    // Effects run after the page is updated, so the block is there; no
    // animation frame (its closure would be one the split bundle cannot hold).
    Effect::new(move |_| {
        let Some(caret) = editing.caret.get() else {
            return;
        };
        if let Some(element) = dom::block_element(caret.block) {
            dom::focus_block(&element, caret.start, caret.end);
        }
    });

    view! {
        <div class="block-editor" node_ref=container>
            <Toolbar />
            <div
                class="prose editor-prose"
                role="textbox"
                aria-multiline="true"
                aria-label=move || t_string!(i18n, editor.label)
            >
                <For
                    each=move || editing.blocks.get()
                    key=|block| block.id
                    children=|block| view! { <BlockView block /> }
                />
            </div>
            <BlockMenu />
            <button
                class="editor-tail"
                type="button"
                tabindex="-1"
                aria-hidden="true"
                on:click=move |_| {
                    editing.tail();
                }
            ></button>
            <p class="editor-help">{move || t_string!(i18n, editor.help)}</p>
            <LinkDialog />
        </div>
    }
}
