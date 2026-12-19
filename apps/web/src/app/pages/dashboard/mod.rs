//! `/{lang}/admin`: the owner's dashboard, the first page of the workshop.

use leptos::prelude::*;

use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// Greets the owner and leads to what they come to do.
#[component]
pub(crate) fn DashboardPage() -> impl IntoView {
    view! {
        <Workshop
            section=Section::Dashboard
            title=|locale, name| td_string!(locale, admin.dashboard.title, name = name).to_string()
            wide=true
        >
            <Greeting />
        </Workshop>
    }
}

/// The page's heading: the owner's first name, then the main actions.
#[component]
fn Greeting() -> impl IntoView {
    let i18n = use_i18n();
    let first_name = use_context::<OwnerIdentity>()
        .map(|owner| owner.first_name)
        .unwrap_or_default();

    let title = Signal::derive(move || {
        format!("{} {first_name}", t_string!(i18n, admin.dashboard.greeting))
    });

    view! {
        <PageHead title lead=|locale| td_string!(locale, admin.dashboard.intro)>
            <a class="btn btn-line" href=move || Page::AdminAvailability.path(i18n.get_locale())>
                {move || t_string!(i18n, admin.dashboard.declare_availability)}
            </a>
            <a class="btn" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                {move || t_string!(i18n, admin.dashboard.new_presentation)}
            </a>
        </PageHead>
    }
}
