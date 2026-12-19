use leptos::prelude::*;

use super::row_actions::RowActions;
use crate::app::routes::Detail;
use crate::features::presentations::PresentationView;
use crate::i18n::{t_string, use_i18n};

/// One presentation in the schedule: its title and hook, its language and
/// size, and what can be done with it.
#[component]
pub(super) fn PresentationRow(
    presentation: PresentationView,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let failed = RwSignal::new(false);
    let PresentationView {
        id,
        language,
        title,
        hook,
        selections,
    } = presentation;
    let count = selections.len();
    let edit = {
        let id = id.clone();
        move || Detail::AdminPresentation.path(i18n.get_locale(), &id)
    };
    let hook = match hook {
        Some(hook) => view! { <span class="t-sub">{hook}</span> }.into_any(),
        None => {
            view! { <span class="t-sub">{move || t_string!(i18n, presentations.no_hook)}</span> }
                .into_any()
        }
    };

    view! {
        <tr>
            <td class="lead">
                <a class="t-title pencil" href=edit>{title.clone()}</a>
                {hook}
                <span class="failure" role="alert">
                    {move || failed.get().then(|| t_string!(i18n, presentations.failed))}
                </span>
            </td>
            <td class="hide-sm">
                <span class="t-mono">{language.to_uppercase()}</span>
            </td>
            <td class="num hide-sm">
                <span class="t-mono">{count}</span>
            </td>
            <td class="end">
                <RowActions id title changed failed />
            </td>
        </tr>
    }
}
