//! The publications put forward on the home page, in their order. The site
//! only links to them: they stay on their network.

mod entry;

use leptos::prelude::*;
use leptos_icons::Icon;

use self::entry::fields;
use super::entry::{Entries, EntryPanel, EntrySection, EntryTable};
use crate::app::layout::{Section, Workshop};
use crate::features::library::{NETWORKS, PostEntry, list_owner_posts};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

const COLUMNS: &[fn(Locale) -> &'static str] = &[
    |locale| td_string!(locale, library.post_title),
    |locale| td_string!(locale, library.network),
    |locale| td_string!(locale, library.published),
];

/// `/{lang}/admin/posts`.
#[component]
pub(crate) fn AdminPostsPage() -> impl IntoView {
    let i18n = use_i18n();
    let posts = Resource::new(|| (), |()| list_owner_posts());
    let entries = Entries::new(Callback::new(move |()| posts.refetch()));
    let cells = Callback::new(move |post: PostEntry| {
        let PostEntry {
            network,
            url,
            published,
            texts,
            ..
        } = post;
        let network = NETWORKS
            .into_iter()
            .find(|(code, _)| *code == network)
            .map(|(_, name)| name);
        view! {
            <td class="lead">
                <a class="t-title pencil" href=url target="_blank" rel="noopener">
                    {move || texts.get(i18n.get_locale()).title.clone()}
                </a>
            </td>
            <td>{network}</td>
            <td><span class="t-mono">{published}</span></td>
        }
        .into_any()
    });
    let draw = Callback::new(move |posts: Vec<PostEntry>| {
        view! {
            <EntryTable
                entries
                rows=posts
                columns=COLUMNS
                cells
                ordered=true
                empty=[
                    |locale| td_string!(locale, admin.sections.posts),
                    |locale| td_string!(locale, library.posts_empty),
                ]
            />
        }
        .into_any()
    });
    let blank = || PostEntry {
        network: NETWORKS[0].0.to_owned(),
        ..PostEntry::default()
    };

    view! {
        <Workshop
            section=Section::Posts
            title=|locale, name| td_string!(locale, library.posts_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.posts).to_owned())
                lead=|locale| td_string!(locale, library.posts_lead)
            >
                <button class="btn" type="button" aria-haspopup="dialog" on:click=move |_| entries.edit(blank())>
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, library.new_post)}
                </button>
            </PageHead>
            <EntryPanel entries id="post-panel" fields=Callback::new(fields) />
            <EntrySection list=posts draw />
        </Workshop>
    }
}
