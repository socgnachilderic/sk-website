use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::clients::ProjectView;
use crate::i18n::use_i18n;

/// A project in a list: its name, where it stands, and the way to it, on
/// the reader's side.
#[component]
pub(crate) fn ProjectRow(project: ProjectView, side: Detail) -> impl IntoView {
    let i18n = use_i18n();
    let ProjectView {
        id, name, stage, ..
    } = project;
    view! {
        <li>
            <div>
                <a class="t-title" href=move || side.path(i18n.get_locale(), &id)>{name}</a>
                <span class="t-sub">{move || stage.told(i18n.get_locale())}</span>
            </div>
        </li>
    }
}
