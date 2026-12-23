use leptos::html::Dialog as DialogElement;
use leptos::prelude::*;
use leptos_icons::Icon;

/// A modal window over the page, for a short form that creates or changes
/// one thing and asks for nothing else. It is the browser's `<dialog>`
/// shown as modal: the rest of the page is inert, Tab stays inside, Escape
/// closes it and the focus returns where it was. A click on the backdrop
/// closes it too.
#[component]
pub(crate) fn Dialog(
    /// Whether it is open.
    open: RwSignal<bool>,
    /// The identifier its title is named by.
    #[prop(into)]
    id: String,
    #[prop(into)] title: Signal<String>,
    /// What it does, under its title.
    #[prop(optional, into)]
    lead: Option<Signal<String>>,
    /// The close button's name.
    #[prop(into)]
    close_label: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let dialog = NodeRef::<DialogElement>::new();
    let title_id = format!("{id}-title");
    let labelled_by = title_id.clone();
    Effect::new(move |_| {
        let Some(dialog) = dialog.get() else { return };

        if open.get() {
            if !dialog.open() {
                _ = dialog.show_modal();
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    view! {
        <dialog
            class="modal"
            id=id
            aria-labelledby=labelled_by
            node_ref=dialog
            on:close=move |_| open.set(false)
            on:click=move |event| {
                // A click on the dialog itself, not its content, is the backdrop.
                if event.target() == event.current_target() {
                    open.set(false);
                }
            }
        >
            <div class="modal-box">
                <header>
                    <div>
                        <h2 id=title_id>{title}</h2>
                        {lead.map(|lead| view! { <p>{lead}</p> })}
                    </div>
                    <button class="ghost" type="button" aria-label=close_label on:click=move |_| open.set(false)>
                        <Icon icon=icondata_lu::LuX />
                    </button>
                </header>
                // The content is drawn while open only, so each opening starts afresh.
                <Show when=move || open.get()>{children()}</Show>
            </div>
        </dialog>
    }
}
