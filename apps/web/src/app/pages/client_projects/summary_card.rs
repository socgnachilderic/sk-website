use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::clients::ProjectView;
use crate::i18n::{t_string, use_i18n};

/// A project in a list: its name, where it stands, and the way to it, on
/// the reader's side.
#[component]
pub(crate) fn ProjectRow(project: ProjectView, side: Detail) -> impl IntoView {
    let i18n = use_i18n();
    let ProjectView {
        id,
        name,
        stage,
        unread,
        ..
    } = project;
    let thread = id.clone();
    view! {
        <li>
            <div>
                <a class="t-title" href=move || side.path(i18n.get_locale(), &id)>{name}</a>
                <span class="t-sub">{move || stage.told(i18n.get_locale())}</span>
            </div>
            {(unread > 0)
                .then(|| view! {
                    <a class="unread" href=move || format!("{}?view=messages", side.path(i18n.get_locale(), &thread))>
                        {move || match unread {
                            1 => t_string!(i18n, client_projects.unread_one).to_owned(),
                            _ => t_string!(i18n, client_projects.unread, count = unread).to_string(),
                        }}
                    </a>
                })}
        </li>
    }
}
