use leptos::prelude::*;

use crate::app::routes::filed_under;
use crate::features::blog::{Form, TopicView};
use crate::i18n::{t_string, use_i18n};

/// One row of chips: every topic and « All ». Each chip is a link, so the
/// filter lives in the address, can be shared and works without JavaScript.
#[component]
pub(super) fn TopicFilter(
    form: Form,
    /// The topic applied, as the address names it.
    current: Option<String>,
    topics: Vec<(TopicView, usize)>,
) -> impl IntoView {
    let i18n = use_i18n();
    let mut topics = topics;

    // An old link may name a topic no article holds any more: still show
    // what filters the list.
    if let Some(current) = &current
        && !topics.iter().any(|(topic, _)| &topic.slug == current)
    {
        topics.push((
            TopicView {
                slug: current.clone(),
                name: current.clone(),
            },
            0,
        ));
    }

    let all_current = current.is_none();
    let chips = topics
        .into_iter()
        .map(|(topic, count)| {
            let here = current.as_ref() == Some(&topic.slug);
            let slug = topic.slug;
            view! {
                <li>
                    <a
                        class="filter-chip"
                        href=move || filed_under(form.page(), i18n.get_locale(), Some(&slug))
                        aria-current=here.then_some("true")
                    >
                        {topic.name}
                        <small>{count}</small>
                    </a>
                </li>
            }
        })
        .collect_view();

    view! {
        <nav class="filters" aria-label=move || form.filter_label(i18n.get_locale())>
            <div class="chip-row">
                <span class="chip-row-label">{move || t_string!(i18n, blog.topic)}</span>
                <ul>
                    <li>
                        <a
                            class="filter-chip"
                            href=move || filed_under(form.page(), i18n.get_locale(), None)
                            aria-current=all_current.then_some("true")
                        >
                            {move || t_string!(i18n, blog.all)}
                        </a>
                    </li>
                    {chips}
                </ul>
            </div>
        </nav>
    }
}
