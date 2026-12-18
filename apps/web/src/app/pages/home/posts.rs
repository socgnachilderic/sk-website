use leptos::prelude::*;

use crate::app::pages::format;
use crate::features::posts::{PostView, fetch_notable_posts};
use crate::i18n::{t_string, use_i18n};

/// A few publications of the owner's networks, as plain links out: no
/// embed, so no network's script or tracker. Absent while there are none.
#[component]
pub(super) fn NotablePosts() -> impl IntoView {
    let i18n = use_i18n();
    let posts = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_notable_posts(lang.code().to_owned()),
    );
    view! {
        <Transition>
            {move || Suspend::new(async move {
                let posts = posts.await.unwrap_or_default();
                (!posts.is_empty()).then(|| view! {
                    <section class="notable-posts layout-container" aria-labelledby="posts-title">
                        <span class="layer">{move || t_string!(i18n, home.posts.layer)}</span>
                        <h2 id="posts-title">{move || t_string!(i18n, home.posts.heading)}</h2>
                        <ul>
                            {posts.into_iter().map(|post| view! { <Post post /> }).collect_view()}
                        </ul>
                    </section>
                })
            })}
        </Transition>
    }
}

#[component]
fn Post(post: PostView) -> impl IntoView {
    let i18n = use_i18n();
    let network = post.network_name();
    let PostView {
        url,
        published,
        title,
        excerpt,
        ..
    } = post;
    view! {
        <li class="post-card">
            <p class="post-meta">
                <span>{network}</span>
                <span>{move || format::year_month(i18n.get_locale(), &published)}</span>
            </p>
            <h3>{title}</h3>
            <p>{excerpt}</p>
            <a class="pencil" href=url>
                {move || t_string!(i18n, home.posts.read_on, network = network)}
            </a>
        </li>
    }
}
