use leptos::prelude::*;

/// One choice of a [`FilterChips`] group: its value, its name and, when
/// known, how many it keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chip<T> {
    pub(crate) value: T,
    pub(crate) label: String,
    pub(crate) count: Option<usize>,
}

/// Pills choosing one of a few values, the chosen one in ink.
#[component]
pub(crate) fn FilterChips<T>(
    /// The choices, in order.
    #[prop(into)]
    chips: Signal<Vec<Chip<T>>>,
    /// The chosen value.
    selected: RwSignal<T>,
    /// What the group chooses, for assistive technologies.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    view! {
        <div class="filter-chips" role="group" aria-label=label>
            {move || {
                chips
                    .get()
                    .into_iter()
                    .map(|chip| {
                        let Chip { value, label, count } = chip;
                        let pressed = {
                            let value = value.clone();
                            move || selected.with(|selected| *selected == value).to_string()
                        };
                        view! {
                            <button
                                class="filter-chip"
                                type="button"
                                aria-pressed=pressed
                                on:click=move |_| selected.set(value.clone())
                            >
                                {label}
                                {count.map(|count| view! { <small>{count}</small> })}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
