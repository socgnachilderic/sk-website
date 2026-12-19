use leptos::prelude::*;
use leptos_icons::Icon;

use super::new_form::NewPresentationForm;
use super::presentation_row::PresentationRow;
use crate::app::layout::{Section, Workshop};
use crate::features::presentations::fetch_presentations;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// Every presentation, the latest changed first, in a schedule; the page's
/// action opens the form that starts a new one.
#[component]
pub(crate) fn PresentationsPage() -> impl IntoView {
    let i18n = use_i18n();
    let list = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_presentations(lang.code().to_owned()),
    );
    let changed = Callback::new(move |()| list.refetch());
    let creating = RwSignal::new(false);

    view! {
        <Workshop
            section=Section::Presentations
            title=|locale, name| td_string!(locale, presentations.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, presentations.heading).to_owned())
                lead=|locale| td_string!(locale, presentations.body)
            >
                <button
                    class="btn"
                    type="button"
                    aria-expanded=move || creating.get().to_string()
                    aria-controls="new-presentation"
                    on:click=move |_| creating.update(|open| *open = !*open)
                >
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, presentations.new_heading)}
                </button>
            </PageHead>
            <Show when=move || creating.get()>
                <NewPresentationForm close=Callback::new(move |()| creating.set(false)) />
            </Show>
            <Transition>
                {move || Suspend::new(async move {
                    let presentations = list.await.ok()?;
                    let total = presentations.len();
                    let view = if presentations.is_empty() {
                        view! {
                            <p class="card empty-card">{move || t_string!(i18n, presentations.empty)}</p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <section class="card">
                                <div class="table-wrap">
                                    <table class="schedule">
                                        <thead>
                                            <tr>
                                                <th scope="col">{move || t_string!(i18n, presentations.col_title)}</th>
                                                <th scope="col" class="hide-sm">{move || t_string!(i18n, presentations.col_language)}</th>
                                                <th scope="col" class="num hide-sm">{move || t_string!(i18n, presentations.col_items)}</th>
                                                <th scope="col">
                                                    <span class="sr-only">{move || t_string!(i18n, presentations.col_actions)}</span>
                                                </th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {presentations
                                                .into_iter()
                                                .map(|presentation| view! { <PresentationRow presentation changed /> })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                                <footer class="table-foot">
                                    <span>{move || t_string!(i18n, presentations.total, count = total).to_string()}</span>
                                    <span class="hide-sm">{move || t_string!(i18n, presentations.tip)}</span>
                                </footer>
                            </section>
                        }
                            .into_any()
                    };
                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}
