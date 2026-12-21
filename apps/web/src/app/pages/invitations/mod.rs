//! The invitations page (`/{lang}/admin/invitations`): who reads what and
//! until when. Each invitation shows the rule of its access; opened, it
//! tells the recruiter's visits and reading and offers to send a link
//! again, to extend the access or to withdraw it. Recruiters are invited
//! from a side panel, here or from a presentation's editor.

mod access_end;
mod access_rule;
mod bulk_revoke;
mod extend_form;
mod invitation_detail;
mod invitation_line;
mod invitation_reading;
mod invitation_table;
mod invite_drawer;
mod known_recruiter;
mod revoke_access;
mod table_state;
mod text_field;

use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

use self::invitation_table::InvitationTable;
pub(crate) use self::invite_drawer::InviteDrawer;
use self::table_state::TableState;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::application_tabs::{ApplicationTab, ApplicationTabs};
use crate::features::invitations::list_invitations;
use crate::features::presentations::fetch_presentations;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

#[component]
pub(crate) fn InvitationsPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let presentation = Memo::new(move |_| query.read().get("presentation"));
    let state = TableState::new();
    let invitations = Resource::new(
        move || {
            (
                i18n.get_locale(),
                presentation.get(),
                state.address.query.get(),
            )
        },
        |(lang, presentation, query)| list_invitations(lang.code().to_owned(), presentation, query),
    );
    let presentations = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_presentations(lang.code().to_owned()),
    );
    let reload = Callback::new(move |()| invitations.refetch());
    let inviting = RwSignal::new(false);
    // `?invite=1`, from the command palette, opens the panel.
    Effect::new(move |_| {
        if query.read().get("invite").is_some() {
            inviting.set(true);
        }
    });
    let choices = Signal::derive(move || {
        presentations
            .get()
            .and_then(Result::ok)
            .unwrap_or_default()
            .into_iter()
            .map(|presentation| (presentation.id, presentation.title))
            .collect::<Vec<_>>()
    });
    // Told once the page is live: the titles come from another resource.
    let narrowed = RwSignal::new(None::<(String, String)>);
    Effect::new(move |_| {
        let chosen = presentation.get();
        narrowed.set(chosen.and_then(|id| {
            choices.with(|choices| choices.iter().find(|(choice, _)| *choice == id).cloned())
        }));
    });

    view! {
        <Workshop
            section=Section::Applications
            leaf=ApplicationTab::Invitations.label()
            title=|locale, name| td_string!(locale, invitations.page_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.applications).to_owned())
                lead=|locale| td_string!(locale, invitations.body)
            >
                <button
                    class="btn"
                    type="button"
                    aria-controls="invite"
                    aria-expanded=move || inviting.get().to_string()
                    on:click=move |_| inviting.set(true)
                >
                    <Icon icon=icondata_lu::LuSend />
                    {move || t_string!(i18n, invitations.invite_heading)}
                </button>
            </PageHead>
            <ApplicationTabs current=ApplicationTab::Invitations />
            <InvitationTable lines=invitations state reload narrowed=narrowed.into() />
            <InviteDrawer open=inviting presentations=choices chosen=presentation reload />
        </Workshop>
    }
}
