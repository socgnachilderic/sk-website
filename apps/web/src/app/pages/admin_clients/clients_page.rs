use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::member::MemberRow;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::client_projects::{OpenProjectPanel, ProjectRow};
use crate::app::pages::entry::{EntrySection, Form, PersonFields};
use crate::app::routes::{Detail, Page};
use crate::features::clients::{
    MemberView, OrganisationView, PersonEntry, ProjectView, invite_member, list_organisations,
    list_projects, remove_member,
};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{
    Alert, Assurance, ConfirmDialog, Drawer, EmptyState, PageHead, Toaster,
};
use crate::shared::hydration::use_hydrated;

/// What is being done to which organisation, page-wide.
#[derive(Debug, Clone, Copy)]
pub(super) struct Team {
    /// The organisation someone is invited into: its identifier.
    into: RwSignal<Option<String>>,
    inviting: RwSignal<bool>,
    /// Who is being taken out, and of where.
    pub(super) leaving: RwSignal<Option<(String, MemberView)>>,
    pub(super) asking: RwSignal<bool>,
    /// A project is being opened for the organisation `into` names.
    opening: RwSignal<bool>,
    changed: Callback<()>,
}

/// `/{lang}/admin/clients`.
#[component]
pub(crate) fn AdminClientsPage() -> impl IntoView {
    let i18n = use_i18n();
    let organisations = Resource::new(
        || (),
        async |()| Ok((list_organisations().await?, list_projects().await?)),
    );
    let team = Team {
        into: RwSignal::new(None),
        inviting: RwSignal::new(false),
        leaving: RwSignal::new(None),
        asking: RwSignal::new(false),
        opening: RwSignal::new(false),
        changed: Callback::new(move |()| organisations.refetch()),
    };
    let draw = Callback::new(
        move |(organisations, projects): (Vec<OrganisationView>, Vec<ProjectView>)| {
            if organisations.is_empty() {
                return view! {
                <EmptyState
                    title=Signal::derive(move || t_string!(i18n, clients.no_client).to_owned())
                    body=Signal::derive(move || t_string!(i18n, clients.no_client_body).to_owned())
                >
                    <a class="btn" href=move || Page::AdminRequests.path(i18n.get_locale())>
                        {move || t_string!(i18n, clients.see_requests)}
                    </a>
                </EmptyState>
            }
            .into_any();
            }

            view! {
                <div class="request-list">
                    {organisations
                        .into_iter()
                        .map(|organisation| {
                            let projects = projects
                                .iter()
                                .filter(|project| project.organisation == organisation.id)
                                .cloned()
                                .collect();
                            view! { <OrganisationCard organisation projects team /> }
                        })
                        .collect_view()}
                </div>
            }
            .into_any()
        },
    );

    view! {
        <Workshop
            section=Section::Clients
            title=|locale, name| td_string!(locale, clients.clients_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.clients).to_owned())
                lead=|locale| td_string!(locale, clients.clients_lead)
            />
            <InvitePanel team />
            <LeaveDialog team />
            <OpenProjectPanel open=team.opening into=team.into changed=team.changed />
            <EntrySection list=organisations draw />
        </Workshop>
    }
}

#[component]
fn OrganisationCard(
    organisation: OrganisationView,
    projects: Vec<ProjectView>,
    team: Team,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let OrganisationView { id, name, members } = organisation;
    let into = StoredValue::new(id.clone());
    let ask = move |open: RwSignal<bool>| {
        move |_| {
            team.into.set(Some(into.get_value()));
            open.set(true);
        }
    };
    let rows = members
        .into_iter()
        .map(|member| view! { <MemberRow organisation=id.clone() member team /> })
        .collect_view();
    view! {
        <section class="card">
            <header class="card-head">
                <h2>{name}</h2>
                <div class="card-actions">
                    <button
                        class="btn btn-line"
                        type="button"
                        aria-haspopup="dialog"
                        disabled=move || !hydrated.get()
                        on:click=ask(team.inviting)
                    >
                        <Icon icon=icondata_lu::LuUserPlus />
                        {move || t_string!(i18n, clients.invite)}
                    </button>
                    <button
                        class="btn btn-line"
                        type="button"
                        aria-haspopup="dialog"
                        disabled=move || !hydrated.get()
                        on:click=ask(team.opening)
                    >
                        <Icon icon=icondata_lu::LuFolderPlus />
                        {move || t_string!(i18n, client_projects.open)}
                    </button>
                </div>
            </header>
            {(!projects.is_empty())
                .then(|| view! {
                    <ul class="people client-projects">
                        {projects
                            .into_iter()
                            .map(|project| view! { <ProjectRow project side=Detail::AdminProject /> })
                            .collect_view()}
                    </ul>
                })}
            <ul class="people">{rows}</ul>
        </section>
    }
}

/// Inviting someone more into an organisation.
#[component]
fn InvitePanel(team: Team) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Drawer
            open=team.inviting
            id="invite-client"
            title=Signal::derive(move || t_string!(i18n, clients.invite).to_owned())
            lead=Signal::derive(move || t_string!(i18n, clients.invite_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            // Drawn anew at each opening, so its fields start blank.
            {move || {
                team.inviting
                    .get()
                    .then(|| team.into.get_untracked())
                    .flatten()
                    .map(|organisation| view! { <InviteForm organisation team /> })
            }}
        </Drawer>
    }
}

#[component]
fn InviteForm(organisation: String, team: Team) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let form = Form::new(PersonEntry::default(), i18n.get_locale_untracked());
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let organisation = StoredValue::new(organisation);
    let invite = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();
            let person = form.values.get_untracked();
            let name = person.full_name();
            let invited = invite_member(organisation.get_value(), person, locale).await;
            pending.try_set(false);

            match invited {
                Ok(()) => {
                    toaster.say(td_string!(locale, clients.invited, name = name).to_string());
                    team.inviting.set(false);
                    team.changed.run(());
                }
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };
    view! {
        <form on:submit=invite>
            <PersonFields form id="new-member" />
            <Alert message=refused />
            <footer class="side-panel-foot">
                <button class="btn btn-line" type="button" on:click=move |_| team.inviting.set(false)>
                    {move || t_string!(i18n, entry.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, client_space.send_invitation)}
                </button>
            </footer>
        </form>
    }
}

/// Taking someone out is a yes or no: they can be invited again.
#[component]
fn LeaveDialog(team: Team) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let named = move || {
        team.leaving.with(|leaving| {
            leaving
                .as_ref()
                .map_or_else(String::new, |(_, member)| member.name.clone())
        })
    };
    let remove = Callback::new(move |()| {
        let Some((organisation, member)) = team.leaving.get_untracked() else {
            return;
        };

        spawn_local(async move {
            let locale = i18n.get_locale_untracked();

            match remove_member(organisation, member.account).await {
                Ok(()) => {
                    toaster
                        .say(td_string!(locale, clients.removed, name = member.name).to_string());
                    team.changed.run(());
                }
                Err(error) => toaster.fail(error.message(locale)),
            }
        });
    });
    view! {
        <ConfirmDialog
            open=team.asking
            id="remove-client"
            title=Signal::derive(move || t_string!(i18n, clients.remove_title, name = named()).to_string())
            lead=Signal::derive(move || t_string!(i18n, clients.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, clients.remove).to_owned())
            assurance=Signal::stored(Assurance::Answer)
            danger=true
            confirmed=remove
        />
    }
}
