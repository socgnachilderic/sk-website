use leptos::html::Ul;
use leptos::prelude::*;

use super::project_tile::ProjectTile;
use crate::app::routes::Page;
use crate::features::portfolio::{CaseStudyCard, fetch_case_studies};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::ArrowIcon;

/// Space between two tiles, in pixels, as `home.css` sets it.
const GAP: f64 = 16.0;

/// The published projects, side by side on a rail that scrolls one tile at
/// a time, then the way to all of them and the rail's arrows.
#[component]
pub(super) fn ProjectRail() -> impl IntoView {
    let i18n = use_i18n();
    let projects = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_case_studies(lang.code().to_owned(), None, None),
    );
    let rail = NodeRef::<Ul>::new();
    // One tile further, or back: the rail's snap points do the rest.
    let slide = move |direction: f64| {
        if let Some(rail) = rail.get() {
            let tile = rail
                .first_element_child()
                .map_or(0.0, |tile| f64::from(tile.client_width()));
            rail.scroll_by_with_x_and_y(direction * (tile + GAP), 0.0);
        }
    };

    view! {
        <Transition>
            {move || Suspend::new(async move {
                let cards = projects
                    .await
                    .map(|list| list.case_studies)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(CaseStudyCard::is_public)
                    .collect::<Vec<_>>();
                let any = !cards.is_empty();
                view! {
                    {any.then(|| view! {
                        <ul class="rail" node_ref=rail tabindex="0" aria-label=move || t_string!(i18n, home.projects.label)>
                            {cards
                                .into_iter()
                                .map(|card| view! { <li><ProjectTile card /></li> })
                                .collect_view()}
                        </ul>
                    })}
                    <div class="rail-foot">
                        <a class="more-link" href=move || Page::Projects.path(i18n.get_locale())>
                            {move || t_string!(i18n, home.projects.all)}
                            <ArrowIcon />
                        </a>
                        {any.then(|| view! {
                            <div class="rail-nav">
                                <button
                                    class="icon-btn"
                                    type="button"
                                    aria-label=move || t_string!(i18n, home.projects.previous)
                                    on:click=move |_| slide(-1.0)
                                >
                                    <span class="flip"><ArrowIcon /></span>
                                </button>
                                <button
                                    class="icon-btn"
                                    type="button"
                                    aria-label=move || t_string!(i18n, home.projects.next)
                                    on:click=move |_| slide(1.0)
                                >
                                    <ArrowIcon />
                                </button>
                            </div>
                        })}
                    </div>
                }
            })}
        </Transition>
    }
}
