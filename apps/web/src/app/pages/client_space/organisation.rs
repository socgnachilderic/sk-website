use leptos::prelude::*;

use super::invite::InviteColleague;
use crate::app::routes::Page;
use crate::features::clients::{MemberView, OrganisationView};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::EmptyState;

/// An organisation as its members see it: its project, then its people.
#[component]
pub(super) fn OrganisationSheet(
    organisation: OrganisationView,
    /// Called once someone was invited.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let OrganisationView { id, name, members } = organisation;
    view! {
        <section class="card">
            <header class="card-head">
                <h2>{name}</h2>
            </header>
            <EmptyState
                title=Signal::derive(move || t_string!(i18n, client_space.no_project).to_owned())
                body=Signal::derive(move || t_string!(i18n, client_space.no_project_body).to_owned())
            >
                <a class="btn" href=move || Page::Contact.path(i18n.get_locale())>
                    {move || t_string!(i18n, client_space.describe)}
                </a>
            </EmptyState>
        </section>
        <section class="card">
            <header class="card-head">
                <h2>{move || t_string!(i18n, client_space.people)}</h2>
                <InviteColleague organisation=id changed />
            </header>
            <People members />
        </section>
    }
}

#[component]
fn People(members: Vec<MemberView>) -> impl IntoView {
    view! {
        <ul class="people">
            {members
                .into_iter()
                .map(|member| {
                    view! {
                        <li>
                            <span class="t-title">{member.name}</span>
                            <span class="t-sub">{member.email}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
