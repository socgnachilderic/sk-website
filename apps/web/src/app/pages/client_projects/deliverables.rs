use leptos::prelude::*;

use crate::features::clients::DeliverableEntry;

/// What was handed over, each leading to where it is read. An address opens
/// in its own tab: the reader comes back to answer.
#[component]
pub(super) fn Deliverables(deliverables: Vec<DeliverableEntry>) -> impl IntoView {
    view! {
        <ul class="deliverables">
            {deliverables
                .into_iter()
                .map(|DeliverableEntry { title, link }| {
                    if link.is_empty() {
                        view! { <li>{title}</li> }.into_any()
                    } else {
                        view! {
                            <li>
                                <a href=link target="_blank" rel="noopener noreferrer">
                                    {title}
                                </a>
                            </li>
                        }
                            .into_any()
                    }
                })
                .collect_view()}
        </ul>
    }
}
