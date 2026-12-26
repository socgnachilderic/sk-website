use leptos::prelude::*;

use super::accept::AcceptPanel;
use super::decline::DeclineDialog;
use super::request::RequestCard;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::entry::EntrySection;
use crate::app::routes::Page;
use crate::features::clients::{RequestView, list_contact_requests};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{EmptyState, PageHead};

/// Which request is being answered, page-wide: the cards come and go under
/// a `Transition`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Answering {
    pub(super) request: RwSignal<Option<RequestView>>,
    pub(super) accepting: RwSignal<bool>,
    pub(super) declining: RwSignal<bool>,
    /// Called once a request was answered.
    pub(super) answered: Callback<()>,
}

/// `/{lang}/admin/requests`.
#[component]
pub(crate) fn AdminRequestsPage() -> impl IntoView {
    let i18n = use_i18n();
    let requests = Resource::new(|| (), |()| list_contact_requests());
    let answering = Answering {
        request: RwSignal::new(None),
        accepting: RwSignal::new(false),
        declining: RwSignal::new(false),
        answered: Callback::new(move |()| requests.refetch()),
    };
    let draw = Callback::new(move |requests: Vec<RequestView>| {
        if requests.is_empty() {
            return view! {
                <EmptyState
                    title=Signal::derive(move || t_string!(i18n, clients.no_request).to_owned())
                    body=Signal::derive(move || t_string!(i18n, clients.no_request_body).to_owned())
                />
            }
            .into_any();
        }

        view! {
            <div class="request-list">
                {requests
                    .into_iter()
                    .map(|request| view! { <RequestCard request answering /> })
                    .collect_view()}
            </div>
        }
        .into_any()
    });

    view! {
        <Workshop
            section=Section::Requests
            title=|locale, name| td_string!(locale, clients.requests_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.requests).to_owned())
                lead=|locale| td_string!(locale, clients.requests_lead)
            >
                <a class="btn btn-line" href=move || Page::Contact.path(i18n.get_locale())>
                    {move || t_string!(i18n, entry.view)}
                </a>
            </PageHead>
            <AcceptPanel answering />
            <DeclineDialog answering />
            <EntrySection list=requests draw />
        </Workshop>
    }
}
