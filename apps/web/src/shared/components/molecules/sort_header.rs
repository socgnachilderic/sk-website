use leptos::prelude::*;
use leptos_icons::Icon;

/// The heading of a column the table can be sorted by: a click sorts by
/// it, a second click goes back to the table's own order.
#[component]
pub(crate) fn SortHeader<T>(
    /// The column's name.
    #[prop(into)]
    label: Signal<String>,
    /// The order this column gives.
    by: T,
    /// The table's own order.
    default: T,
    /// The order in force.
    sort: RwSignal<T>,
    /// The column sorts the latest or the largest first.
    #[prop(optional)]
    descending: bool,
    /// Extra classes of the cell.
    #[prop(optional)]
    class: &'static str,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let active = move || sort.get() == by;
    let aria = move || {
        if !active() {
            "none"
        } else if descending {
            "descending"
        } else {
            "ascending"
        }
    };
    view! {
        <th scope="col" class=class aria-sort=aria>
            <button
                class="sort-header"
                type="button"
                on:click=move |_| sort.set(if active() { default } else { by })
            >
                {label}
                <span aria-hidden="true" class:on=active>
                    {move || if descending {
                        view! { <Icon icon=icondata_lu::LuArrowDown /> }
                    } else {
                        view! { <Icon icon=icondata_lu::LuArrowUp /> }
                    }}
                </span>
            </button>
        </th>
    }
}
