use leptos::prelude::*;

use super::super::technologies::TechnologyTags;
use crate::app::pages::format;
use crate::app::routes::Page;
use crate::features::portfolio::CaseStudyCard;
use crate::i18n::{t_string, use_i18n};

/// What a recruiter reads in thirty seconds, on the first screen: the
/// project, my role, the period, the team, the figures and the main
/// technologies, beside the project's drawing.
#[component]
pub(super) fn Overview(card: CaseStudyCard) -> impl IntoView {
    let i18n = use_i18n();
    let CaseStudyCard {
        kind,
        title,
        tagline,
        role,
        started,
        ended,
        team_size,
        visibility,
        figures,
        technologies,
        visual,
        visual_alt,
        ..
    } = card;
    let period = move || format::period(i18n.get_locale(), &started, ended.as_deref());
    let team = move || format::team(i18n.get_locale(), team_size);

    view! {
        <section class="case-overview layout-container">
            <div class="case-heading">
                <a class="back-link" href=move || Page::Projects.path(i18n.get_locale())>
                    {move || t_string!(i18n, case_study.back)}
                </a>
                <span class="layer">{move || format::kind(i18n.get_locale(), &kind)}</span>
                <h1>{title}</h1>
                <p class="tagline">{tagline}</p>
                {match visibility.as_str() {
                    "private" => Some(view! { <p class="draft-note">{move || t_string!(i18n, case_study.draft_note)}</p> }.into_any()),
                    "restricted" => Some(view! { <p class="draft-note">{move || t_string!(i18n, case_study.restricted_note)}</p> }.into_any()),
                    _ => None,
                }}
                <dl class="case-facts">
                    <div>
                        <dt>{move || t_string!(i18n, case_study.role)}</dt>
                        <dd>{role}</dd>
                    </div>
                    <div>
                        <dt>{move || t_string!(i18n, case_study.period)}</dt>
                        <dd>{period}</dd>
                    </div>
                    <div>
                        <dt>{move || t_string!(i18n, case_study.team)}</dt>
                        <dd>{team}</dd>
                    </div>
                </dl>
                <h2 class="sr-only">{move || t_string!(i18n, case_study.figures)}</h2>
                <dl class="key-figures key-figures-large">
                    {figures
                        .into_iter()
                        .map(|(value, label)| view! {
                            <div>
                                <dt>{label}</dt>
                                <dd>{value}</dd>
                            </div>
                        })
                        .collect_view()}
                </dl>
                <h2 class="sr-only">{move || t_string!(i18n, case_study.technologies)}</h2>
                <TechnologyTags technologies />
            </div>
            <div class="case-visual" role="img" aria-label=visual_alt inner_html=visual></div>
        </section>
    }
}
