use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos_icons::Icon;

/// A panel sliding in from the right, over a scrim: a form that belongs
/// to the page without leaving it. Escape, the scrim and the close button
/// close it; while closed it is inert.
#[component]
pub(crate) fn Drawer(
    /// Whether it is open.
    open: RwSignal<bool>,
    /// The identifier its title is named by.
    id: &'static str,
    #[prop(into)] title: Signal<String>,
    /// What the panel does, under its title.
    #[prop(optional, into)]
    lead: Option<Signal<String>>,
    /// The close button's name.
    #[prop(into)]
    close_label: Signal<String>,
    children: Children,
) -> impl IntoView {
    let title_id = format!("{id}-title");
    let labelled_by = title_id.clone();
    let panel = NodeRef::<leptos::html::Aside>::new();
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && open.get_untracked() {
            open.set(false);
        }
    });
    on_cleanup(move || escape.remove());
    // Opening moves the focus into the panel, on its first field.
    Effect::new(move |_| {
        if open.get()
            && let Some(panel) = panel.get()
            && let Ok(Some(field)) = panel.query_selector("input, select, textarea, button")
            && let Ok(field) = field.dyn_into::<leptos::web_sys::HtmlElement>()
        {
            _ = field.focus();
        }
    });

    view! {
        <div class="side-panel-scrim" class:open=move || open.get() aria-hidden="true" on:click=move |_| open.set(false)></div>
        <aside
            class="side-panel"
            class:open=move || open.get()
            id=id
            role="dialog"
            aria-modal="true"
            aria-labelledby=labelled_by
            inert=move || !open.get()
            node_ref=panel
        >
            <header>
                <div>
                    <h2 id=title_id>{title}</h2>
                    {lead.map(|lead| view! { <p>{lead}</p> })}
                </div>
                <button class="ghost" type="button" aria-label=close_label on:click=move |_| open.set(false)>
                    <Icon icon=icondata_lu::LuX />
                </button>
            </header>
            <div class="side-panel-body">{children()}</div>
        </aside>
    }
}
