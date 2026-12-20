//! The editor's toolbar: what the shortcuts do, within reach of the mouse.
//! Its buttons never take the focus, so the selection stays where it is;
//! the keyboard has the shortcuts their tooltips name, so they stay out of
//! the tab order.

use leptos::prelude::*;
use leptos_icons::Icon;

use super::dom;
use super::keys::{code, open_menu, start_link};
use super::state::Editing;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Tooltip;

#[component]
fn ToolButton(
    icon: icondata_core::Icon,
    #[prop(into)] label: Signal<String>,
    act: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Tooltip text=label>
            <button
                class="ghost editor-tool"
                type="button"
                tabindex="-1"
                aria-label=label
                on:mousedown=move |event| {
                    event.prevent_default();
                    act();
                }
            >
                <Icon icon />
            </button>
        </Tooltip>
    }
}

#[component]
pub(super) fn Toolbar() -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let on_current = move |act: fn(Editing, u32)| {
        move || {
            if let Some(id) = editing.current.get_untracked() {
                act(editing, id);
            }
        }
    };
    view! {
        <div class="editor-toolbar" role="toolbar" aria-label=move || t_string!(i18n, editor.toolbar)>
            <ToolButton
                icon=icondata_lu::LuBold
                label=Signal::derive(move || t_string!(i18n, editor.bold).to_owned())
                act=|| dom::command("bold", None)
            />
            <ToolButton
                icon=icondata_lu::LuItalic
                label=Signal::derive(move || t_string!(i18n, editor.italic).to_owned())
                act=|| dom::command("italic", None)
            />
            <ToolButton
                icon=icondata_lu::LuCode
                label=Signal::derive(move || t_string!(i18n, editor.code).to_owned())
                act=on_current(code)
            />
            <ToolButton
                icon=icondata_lu::LuLink
                label=Signal::derive(move || t_string!(i18n, editor.link).to_owned())
                act=on_current(start_link)
            />
            <ToolButton
                icon=icondata_lu::LuPilcrow
                label=Signal::derive(move || t_string!(i18n, editor.turn).to_owned())
                act=on_current(open_menu)
            />
        </div>
    }
}
