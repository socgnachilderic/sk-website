use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use super::desk::CaseStudyDesk;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::portfolio::fetch_case_study_editor;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// `/{lang}/admin/case-studies/{slug}?language=fr|en`.
#[component]
pub(crate) fn CaseStudyEditorPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let query = use_query_map();
    // The language of the text; the page's own by default.
    let language = Memo::new(move |_| {
        query
            .read()
            .get("language")
            .filter(|code| Locale::from_code(code).is_some())
            .unwrap_or_else(|| i18n.get_locale_untracked().code().to_owned())
    });
    let editor = Resource::new(
        move || {
            (
                params.read().get("slug").unwrap_or_default(),
                language.get(),
            )
        },
        |(slug, language)| fetch_case_study_editor(slug, language),
    );
    let leaf = RwSignal::new(String::new());

    view! {
        <Workshop
            section=Section::CaseStudies
            title=|locale, name| td_string!(locale, studies.title, name = name).to_string()
            leaf=leaf
            wide=true
        >
            <Transition>
                {move || Suspend::new(async move {
                    let view = match editor.await {
                        Ok(Some(case_study)) => {
                            let language = language.get_untracked();
                            view! { <CaseStudyDesk case_study language leaf /> }.into_any()
                        }
                        Ok(None) => view! {
                            <PageHead title=Signal::derive(move || t_string!(i18n, studies.not_found).to_owned()) />
                            <a class="more-link" href=move || Page::AdminCaseStudies.path(i18n.get_locale())>
                                {move || t_string!(i18n, studies.back)}
                            </a>
                        }
                        .into_any(),
                        Err(_) => view! {
                            <p class="hint" role="alert">{move || t_string!(i18n, studies.unavailable)}</p>
                        }
                        .into_any(),
                    };
                    Some(view)
                })}
            </Transition>
        </Workshop>
    }
}
