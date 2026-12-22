use leptos::prelude::*;

/// What a page shows while it has nothing to list: a drawn gap in a line,
/// what is missing, and the action that fills it.
#[component]
pub(crate) fn EmptyState(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] body: Signal<String>,
    /// The action that fills the page.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <section class="empty-state">
            <svg viewBox="0 0 260 96" aria-hidden="true">
                <path class="drawn" d="M12 48H118" />
                <path class="dotted" d="M136 48H150" />
                <path class="faint" d="M196 48H248" />
                <path class="measure" d="M118 70v14M196 70v14M118 77H196" />
                <circle class="bead" cx="170" cy="66" r="8" />
            </svg>
            <h2>{title}</h2>
            <p>{body}</p>
            {children.map(|action| action())}
        </section>
    }
}
