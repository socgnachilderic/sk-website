use leptos::prelude::*;

use crate::app::routes::Page;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Tab, Tabs};

/// The two views of the applications: the presentations composed, and the
/// invitations that sent them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApplicationTab {
    Presentations,
    Invitations,
}

impl ApplicationTab {
    pub(crate) fn label(self) -> Signal<String> {
        let i18n = use_i18n();
        match self {
            Self::Presentations => {
                Signal::derive(move || t_string!(i18n, admin.sections.presentations).to_owned())
            }
            Self::Invitations => {
                Signal::derive(move || t_string!(i18n, admin.sections.invitations).to_owned())
            }
        }
    }

    fn page(self) -> Page {
        match self {
            Self::Presentations => Page::AdminPresentations,
            Self::Invitations => Page::AdminInvitations,
        }
    }
}

/// The tabs of the applications, under the page's heading.
#[component]
pub(crate) fn ApplicationTabs(current: ApplicationTab) -> impl IntoView {
    let i18n = use_i18n();
    let tabs = [ApplicationTab::Presentations, ApplicationTab::Invitations]
        .into_iter()
        .map(|tab| Tab {
            href: Signal::derive(move || tab.page().path(i18n.get_locale()).to_owned()),
            label: tab.label(),
            count: Signal::stored(None),
            current: tab == current,
        })
        .collect();
    view! { <Tabs label=move || t_string!(i18n, admin.application_tabs).to_owned() tabs /> }
}
