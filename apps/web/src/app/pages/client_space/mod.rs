//! The client's space: the way in for a visitor, and for a client their
//! organisation, its project and its people.

mod entrance;
mod invite;
mod organisation;

use leptos::prelude::*;

use self::entrance::Entrance;
use self::organisation::OrganisationSheet;
use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::clients::{OrganisationView, SpaceView, fetch_client_space};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// `/{lang}/client-space`.
#[component]
pub(crate) fn ClientSpacePage() -> impl IntoView {
    let i18n = use_i18n();
    let space = Resource::new(|| (), |()| fetch_client_space());
    let changed = Callback::new(move |()| space.refetch());

    view! {
        <Desk
            title=|locale, name| td_string!(locale, client_space.title, name = name).to_string()
            sheet=|locale| td_string!(locale, client_space.sheet)
        >
            <Transition>
                {move || Suspend::new(async move {
                    match space.await {
                        Ok(SpaceView::Visitor(entry)) => view! { <Entrance entry /> }.into_any(),
                        Ok(SpaceView::Owner) => view! { <OwnersWay /> }.into_any(),
                        Ok(SpaceView::Open(organisations)) => {
                            view! { <Organisations organisations changed /> }.into_any()
                        }
                        Err(error) => {
                            view! {
                                <p class="failure" role="alert">{move || error.message(i18n.get_locale())}</p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
        </Desk>
    }
}

/// The owner manages every space from the workshop.
#[component]
fn OwnersWay() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <PageHead
            title=Signal::derive(move || t_string!(i18n, client_space.heading).to_owned())
            lead=|locale| td_string!(locale, client_space.owner_lead)
        >
            <a class="btn" href=move || Page::AdminClients.path(i18n.get_locale())>
                {move || t_string!(i18n, client_space.owner_way)}
            </a>
        </PageHead>
    }
}

#[component]
fn Organisations(organisations: Vec<OrganisationView>, changed: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();

    if organisations.is_empty() {
        return view! {
            <PageHead
                title=Signal::derive(move || t_string!(i18n, client_space.heading).to_owned())
                lead=|locale| td_string!(locale, client_space.no_space)
            >
                <a class="btn" href=move || Page::Contact.path(i18n.get_locale())>
                    {move || t_string!(i18n, header.contact)}
                </a>
            </PageHead>
        }
        .into_any();
    }

    view! {
        <PageHead
            title=Signal::derive(move || t_string!(i18n, client_space.heading).to_owned())
            lead=|locale| td_string!(locale, client_space.lead)
        >
            <a class="btn btn-line" href=move || Page::Account.path(i18n.get_locale())>
                {move || t_string!(i18n, client_space.account)}
            </a>
        </PageHead>
        {organisations
            .into_iter()
            .map(|organisation| view! { <OrganisationSheet organisation changed /> })
            .collect_view()}
    }
    .into_any()
}
