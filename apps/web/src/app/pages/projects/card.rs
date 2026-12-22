use leptos::prelude::*;

use super::technologies::TechnologyTags;
use crate::app::pages::format;
use crate::app::routes::Detail;
use crate::features::portfolio::CaseStudyCard;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::ArrowIcon;

/// A project in a list: what it is, my part, its figures and its main
/// technologies, readable in thirty seconds.
#[component]
pub(super) fn ProjectCard(card: CaseStudyCard) -> impl IntoView {
    let i18n = use_i18n();
    let href = {
        let slug = card.slug.clone();
        move || Detail::CaseStudy.path(i18n.get_locale(), &slug)
    };
    let kind = card.kind.clone();
    let (started, ended) = (card.started.clone(), card.ended.clone());
    let facts = move || {
        let locale = i18n.get_locale();
        format!(
            "{} · {}",
            format::kind(locale, &kind),
            format::period(locale, &started, ended.as_deref())
        )
    };

    view! {
        <article class="project-card">
            <div class="project-visual" role="img" aria-label=card.visual_alt inner_html=card.visual></div>
            <div class="project-text">
                <p class="layer">
                    {facts}
                    {match card.visibility.as_str() {
                        "private" => Some(view! { <span class="draft-tag">{move || t_string!(i18n, projects.draft)}</span> }.into_any()),
                        "restricted" => Some(view! { <span class="draft-tag">{move || t_string!(i18n, projects.restricted)}</span> }.into_any()),
                        _ => None,
                    }}
                </p>
                <h2>
                    <a href=href.clone()>{card.title}</a>
                </h2>
                <p class="tagline">{card.tagline}</p>
                <p class="role">{card.role}</p>
                <dl class="key-figures">
                    {card
                        .figures
                        .into_iter()
                        .map(|(value, label)| view! {
                            <div>
                                <dt>{label}</dt>
                                <dd>{value}</dd>
                            </div>
                        })
                        .collect_view()}
                </dl>
                <TechnologyTags technologies=card.technologies />
                <a class="read-more" href=href tabindex="-1" aria-hidden="true">
                    {move || t_string!(i18n, projects.read)}
                    <ArrowIcon />
                </a>
            </div>
        </article>
    }
}
