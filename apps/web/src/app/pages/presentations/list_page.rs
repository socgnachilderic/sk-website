use leptos::prelude::*;

use super::new_form::NewPresentationForm;
use super::presentation_row::PresentationRow;
use crate::app::layout::{Section, Workshop};
use crate::features::presentations::fetch_presentations;
use crate::i18n::{t_string, td_string, use_i18n};

/// Every presentation, the latest changed first, under the form that starts
/// a new one.
#[component]
pub(crate) fn PresentationsPage() -> impl IntoView {
    let i18n = use_i18n();
    let list = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_presentations(lang.code().to_owned()),
    );
    let changed = Callback::new(move |()| list.refetch());

    view! {
        <Workshop
            section=Section::Presentations
            title=|locale, name| td_string!(locale, presentations.title, name = name).to_string()
        >
            <section class="panel">
                <h1>{move || t_string!(i18n, presentations.heading)}</h1>
                <p>{move || t_string!(i18n, presentations.body)}</p>
            </section>
            <NewPresentationForm />
            <Transition>
                {move || Suspend::new(async move {
                    let presentations = list.await.ok()?;
                    let view = if presentations.is_empty() {
                        view! {
                            <p class="presentations-empty">
                                {move || t_string!(i18n, presentations.empty)}
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <ul class="presentations">
                                {presentations
                                    .into_iter()
                                    .map(|presentation| view! { <PresentationRow presentation changed /> })
                                    .collect_view()}
                            </ul>
                        }
                            .into_any()
                    };
                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}
