//! The owner's tasks for a project, in four columns. A task is dragged by
//! the mouse from anywhere on its card, by the finger from its handle, so
//! that the page still scrolls; the arrow keys move it from the handle, and
//! its form names a column for whoever prefers to choose.

mod card;
mod desk;
mod drag;
mod task_form;

use leptos::prelude::*;
use leptos_icons::Icon;

use self::card::TaskCard;
use self::desk::BoardDesk;
use self::task_form::TaskDialog;
use crate::features::clients::{BoardView, Column};
use crate::i18n::{t_string, use_i18n};

#[component]
pub(super) fn Board(project: String, board: BoardView) -> impl IntoView {
    let i18n = use_i18n();
    let desk = BoardDesk::new(project, board);
    view! {
        <p class="board-help t-sub" id="board-help">{move || t_string!(i18n, board.help)}</p>
        <div class="lanes">
            {Column::ALL.map(|column| view! { <Lane column desk /> }).collect_view()}
        </div>
        <p class="sr-only" aria-live="assertive">{move || desk.said.get()}</p>
        <Ghost desk />
        <TaskDialog desk />
    }
}

#[component]
fn Lane(column: Column, desk: BoardDesk) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = desk.hydrated;
    let count = move || desk.board.with(|board| board.tasks(column).len());
    let at_the_end = move || desk.drops_last(column);
    view! {
        <section class="lane" data-column=column.code() aria-labelledby=format!("lane-{}", column.code())>
            <header>
                <h2 id=format!("lane-{}", column.code())>{move || column.label(i18n.get_locale())}</h2>
                <small>{count}</small>
            </header>
            <ul class:drops-last=at_the_end>
                <For
                    each=move || desk.board.with(|board| board.tasks(column).to_vec())
                    key=Clone::clone
                    let(task)
                >
                    <TaskCard task desk />
                </For>
            </ul>
            <button
                class="lane-add"
                type="button"
                aria-haspopup="dialog"
                disabled=move || !hydrated.get()
                on:click=move |_| desk.write_new(column)
            >
                <Icon icon=icondata_lu::LuPlus />
                {move || t_string!(i18n, board.add)}
            </button>
        </section>
    }
}

/// What follows the pointer while a task is dragged.
#[component]
fn Ghost(desk: BoardDesk) -> impl IntoView {
    move || {
        desk.drag.get().filter(|drag| drag.lifted).map(|drag| {
            view! {
                <div
                    class="task-ghost"
                    aria-hidden="true"
                    style:left=format!("{}px", drag.x)
                    style:top=format!("{}px", drag.y)
                >
                    {drag.title}
                </div>
            }
        })
    }
}
