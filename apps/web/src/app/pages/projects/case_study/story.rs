use leptos::prelude::*;

use super::super::technologies::TechnologyTags;
use crate::features::document::{BlockView, DocumentBlocks};
use crate::features::portfolio::TechnologyLink;
use crate::i18n::{t_string, use_i18n};

/// The whole story, with its contents in the margin.
#[component]
pub(super) fn Story(blocks: Vec<BlockView>, technologies: Vec<TechnologyLink>) -> impl IntoView {
    let i18n = use_i18n();
    let contents: Vec<(String, String)> = blocks
        .iter()
        .filter_map(|block| match block {
            BlockView::Heading {
                level: 2,
                text,
                anchor,
                ..
            } => Some((anchor.clone(), text.clone())),
            _ => None,
        })
        .collect();

    view! {
        <section class="case-story layout-container" aria-labelledby="story-heading">
            <aside class="story-contents">
                <h2 id="story-heading">{move || t_string!(i18n, case_study.story)}</h2>
                {(!contents.is_empty())
                    .then(|| view! {
                        <nav aria-label=move || t_string!(i18n, case_study.contents)>
                            <ol>
                                {contents
                                    .into_iter()
                                    .map(|(anchor, text)| view! {
                                        <li>
                                            <a href=format!("#{anchor}")>{text}</a>
                                        </li>
                                    })
                                    .collect_view()}
                            </ol>
                        </nav>
                    })}
            </aside>
            <article class="story-body prose">
                <DocumentBlocks blocks />
                <h2>{move || t_string!(i18n, case_study.all_technologies)}</h2>
                <TechnologyTags technologies />
            </article>
        </section>
    }
}
