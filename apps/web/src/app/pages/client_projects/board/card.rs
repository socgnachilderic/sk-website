use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos_icons::Icon;

use super::desk::BoardDesk;
use super::drag;
use crate::features::clients::{Arrow, TaskView};
use crate::i18n::{t_string, use_i18n};

/// A task: its title opens it, its handle moves it.
#[component]
pub(super) fn TaskCard(task: TaskView, desk: BoardDesk) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = desk.hydrated;
    let held = StoredValue::new(task.clone());
    // A drag that ends over the title is not a click on it.
    let dragged = StoredValue::new(false);
    let id = move || held.with_value(|task| task.id.clone());
    let lifted = move || {
        desk.drag.with(|drag| {
            drag.as_ref()
                .is_some_and(|drag| drag.lifted && held.with_value(|task| task.id == drag.task))
        })
    };
    let step = move |event: KeyboardEvent| {
        if let Some(arrow) = Arrow::of(&event.key()) {
            event.prevent_default();
            desk.step(id(), arrow);
        }
    };
    let TaskView { id, title, note } = task;
    let named = title.clone();
    view! {
        <li
            class="task"
            data-task=id
            class:lifted=lifted
            class:drops-before=move || held.with_value(|task| desk.drops_before(&task.id))
            on:pointerdown=move |event| {
                dragged.set_value(false);
                held.with_value(|task| drag::press(desk, task, &event));
            }
            on:pointermove=move |event| drag::pull(desk, &event)
            on:pointerup=move |_| dragged.set_value(drag::release(desk))
            on:pointercancel=move |_| drag::drop_nowhere(desk)
        >
            <button
                class="grip"
                type="button"
                aria-label=move || t_string!(i18n, board.handle, title = &named).to_string()
                aria-describedby="board-help"
                disabled=move || !hydrated.get()
                on:keydown=step
            >
                <Icon icon=icondata_lu::LuGripVertical />
            </button>
            <button
                class="task-title"
                type="button"
                aria-haspopup="dialog"
                disabled=move || !hydrated.get()
                on:click=move |_| {
                    if !dragged.get_value() {
                        desk.write(held.get_value());
                    }
                }
            >
                {title}
                {(!note.is_empty()).then(|| view! { <small>{note}</small> })}
            </button>
        </li>
    }
}
