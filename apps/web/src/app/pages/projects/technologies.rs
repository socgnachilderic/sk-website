use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::portfolio::TechnologyLink;
use crate::i18n::use_i18n;

/// Technologies as tags, each leading to the projects that use it.
#[component]
pub(super) fn TechnologyTags(technologies: Vec<TechnologyLink>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <ul class="tech-tags">
            {technologies
                .into_iter()
                .map(|technology| {
                    let slug = technology.slug;
                    let href = move || Detail::Technology.path(i18n.get_locale(), &slug);
                    view! {
                        <li>
                            <a href=href>{technology.name}</a>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
