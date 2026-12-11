use leptos::prelude::*;

/// A full-width page section with a centred content column.
#[component]
pub(crate) fn Section(
    #[prop(optional, into)] id: Option<String>,
    /// Classes appended to the default ones.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section id=id class=format!("py-20 {class}")>
            <div class="relative layout-container">{children()}</div>
        </section>
    }
}

/// Section title whose first word is highlighted: "**My** Resume".
#[component]
pub(crate) fn SectionTitle(highlight: &'static str, title: &'static str) -> impl IntoView {
    view! {
        <h2 class="text-4xl font-semibold mb-16">
            <span class="text-red-500">{highlight}</span>
            " "
            {title}
        </h2>
    }
}
