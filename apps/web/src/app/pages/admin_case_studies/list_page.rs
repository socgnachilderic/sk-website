use leptos::prelude::*;

use super::visibility_pill;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Detail;
use crate::features::portfolio::{CaseStudyLineView, list_owner_case_studies};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{EmptyState, PageHead, Skeleton};

/// `/{lang}/admin/case-studies`: every case study, drafts included, the
/// latest started first; each opens in the editor.
#[component]
pub(crate) fn AdminCaseStudiesPage() -> impl IntoView {
    let i18n = use_i18n();
    let lines = Resource::new(
        move || i18n.get_locale(),
        |lang| list_owner_case_studies(lang.code().to_owned()),
    );

    view! {
        <Workshop
            section=Section::CaseStudies
            title=|locale, name| td_string!(locale, studies.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.case_studies).to_owned())
                lead=|locale| td_string!(locale, studies.lead)
            />
            <section class="card table-card">
                <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                    {move || Suspend::new(async move {
                        match lines.await {
                            Ok(lines) if lines.is_empty() => view! {
                                <EmptyState
                                    title=Signal::derive(move || t_string!(i18n, admin.sections.case_studies).to_owned())
                                    body=Signal::derive(move || t_string!(i18n, studies.empty).to_owned())
                                />
                            }
                            .into_any(),
                            Ok(lines) => view! { <Rows lines /> }.into_any(),
                            Err(_) => view! {
                                <p class="hint" role="alert">{move || t_string!(i18n, studies.unavailable)}</p>
                            }
                            .into_any(),
                        }
                    })}
                </Transition>
            </section>
        </Workshop>
    }
}

#[component]
fn Rows(lines: Vec<CaseStudyLineView>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, studies.column_title)}</th>
                        <th scope="col">{move || t_string!(i18n, studies.column_readers)}</th>
                        <th scope="col" class="hide-sm">{move || t_string!(i18n, studies.column_started)}</th>
                    </tr>
                </thead>
                <tbody>
                    {lines
                        .into_iter()
                        .map(|line| {
                            let CaseStudyLineView { slug, title, visibility, started } = line;
                            let edit = move || Detail::AdminCaseStudy.path(i18n.get_locale(), &slug);
                            view! {
                                <tr>
                                    <td class="lead">
                                        <a class="t-title pencil" href=edit>{title}</a>
                                    </td>
                                    <td>
                                        {move || {
                                            let (label, class) = visibility_pill(i18n.get_locale(), visibility);
                                            view! { <span class=format!("pill {class}")>{label}</span> }
                                        }}
                                    </td>
                                    <td class="hide-sm">
                                        <span class="t-mono">{started}</span>
                                    </td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
}
