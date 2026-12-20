use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::hooks::use_query_map;

use super::list_state::ListState;
use super::new_form::NewPresentationForm;
use super::presentation_table::PresentationTable;
use crate::app::layout::{Section, Workshop};
use crate::app::pages::application_tabs::{ApplicationTab, ApplicationTabs};
use crate::features::presentations::fetch_presentation_lines;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Dialog, EmptyState, PageHead, Skeleton};

/// Every presentation in a table the owner filters and sorts; the page's
/// action opens the form that starts a new one.
#[component]
pub(crate) fn PresentationsPage() -> impl IntoView {
    let i18n = use_i18n();
    let lines = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_presentation_lines(lang.code().to_owned()),
    );
    let changed = Callback::new(move |()| lines.refetch());
    let creating = RwSignal::new(false);
    let state = ListState::new();
    // `?new=1`, from the command palette, opens the form.
    let query = use_query_map();
    Effect::new(move |_| {
        if query.read().get("new").is_some() {
            creating.set(true);
        }
    });

    view! {
        <Workshop
            section=Section::Applications
            leaf=ApplicationTab::Presentations.label()
            title=|locale, name| td_string!(locale, presentations.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.applications).to_owned())
                lead=|locale| td_string!(locale, presentations.body)
            >
                <button
                    class="btn"
                    type="button"
                    aria-haspopup="dialog"
                    on:click=move |_| creating.set(true)
                >
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, presentations.new_heading)}
                </button>
            </PageHead>
            <ApplicationTabs current=ApplicationTab::Presentations />
            <Dialog
                open=creating
                id="new-presentation"
                title=Signal::derive(move || t_string!(i18n, presentations.new_heading).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            >
                <NewPresentationForm close=Callback::new(move |()| creating.set(false)) />
            </Dialog>
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let lines = lines.await.ok()?;
                    let view = if lines.is_empty() {
                        view! {
                            <EmptyState
                                title=Signal::derive(move || t_string!(i18n, presentations.empty_title).to_owned())
                                body=Signal::derive(move || t_string!(i18n, presentations.empty).to_owned())
                            >
                                <button class="btn btn-line" type="button" on:click=move |_| creating.set(true)>
                                    {move || t_string!(i18n, presentations.new_heading)}
                                </button>
                            </EmptyState>
                        }
                            .into_any()
                    } else {
                        view! { <PresentationTable lines state changed /> }.into_any()
                    };
                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}
