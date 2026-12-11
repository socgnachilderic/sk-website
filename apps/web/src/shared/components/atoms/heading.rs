use leptos::prelude::*;

/// Heading level, from the section title (`H3`) to the card title (`H5`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Level {
    /// Section title, underlined by a short red bar.
    #[default]
    H3,
    H4,
    H5,
}

#[component]
pub(crate) fn Heading(
    #[prop(optional)] level: Level,
    /// Classes appended to the default ones.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    match level {
        Level::H3 => view! {
            <h3 class=format!("font-normal text-3xl {class}")>{children()}</h3>
            <span class="block w-7 h-0.5 bg-red-500 mt-1! mb-12!"></span>
        }
        .into_any(),
        Level::H4 => {
            view! { <h4 class=format!("font-normal text-2xl {class}")>{children()}</h4> }.into_any()
        }
        Level::H5 => view! { <h5 class=format!("text-xl font-semibold {class}")>{children()}</h5> }
            .into_any(),
    }
}
