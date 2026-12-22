use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::portfolio::CaseStudyCard;
use crate::i18n::use_i18n;

/// How many technologies a tile names.
const TECHNOLOGIES: usize = 3;

/// A project on the home page's rail: its drawing, my part, a figure and
/// its main technologies; the whole tile leads to the case study.
#[component]
pub(super) fn ProjectTile(card: CaseStudyCard) -> impl IntoView {
    let i18n = use_i18n();
    let slug = card.slug;
    let href = move || Detail::CaseStudy.path(i18n.get_locale(), &slug);
    let figure = card
        .figures
        .into_iter()
        .next()
        .map(|(value, label)| view! { <span class="metric">{value} " " {label}</span> });
    view! {
        <a class="project-tile" href=href>
            <div class="cover project-visual" role="img" aria-label=card.visual_alt inner_html=card.visual></div>
            <div class="body">
                <h3>{card.title}</h3>
                <span class="meta">{card.role}</span>
                {figure}
                <ul class="tags">
                    {card
                        .technologies
                        .into_iter()
                        .take(TECHNOLOGIES)
                        .map(|technology| view! { <li>{technology.name}</li> })
                        .collect_view()}
                </ul>
            </div>
        </a>
    }
}
