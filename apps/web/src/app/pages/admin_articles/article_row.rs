use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::language_name;
use crate::app::routes::Detail;
use crate::features::blog::{ArticleLineView, Standing, delete_article, feature_article};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Toaster, Tooltip};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

/// What a language's standing reads as, and the pill it wears.
fn standing(locale: Locale, standing: Standing) -> (&'static str, &'static str) {
    match standing {
        Standing::Draft => (td_string!(locale, writing.draft), "draft"),
        Standing::Changed => (td_string!(locale, writing.changed), "warn"),
        Standing::Published => (td_string!(locale, writing.published), "read"),
    }
}

/// One article in the table: its title and topics, where each language
/// stands, whether the home page puts it forward, when it was last written,
/// and its removal.
#[component]
pub(super) fn ArticleRow(
    line: ArticleLineView,
    /// Articles whose removal waits for its notification to end.
    hidden: RwSignal<Vec<String>>,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let ArticleLineView {
        id,
        title,
        languages,
        written,
        featured,
        topics,
    } = line;
    let edit = {
        let id = id.clone();
        move || Detail::AdminArticle.path(i18n.get_locale(), &id)
    };
    let pills = languages
        .into_iter()
        .map(|(code, state)| {
            view! {
                <span class="article-language">
                    <span class="t-mono">{code.to_uppercase()}</span>
                    {move || {
                        let locale = i18n.get_locale();
                        let (label, class) = standing(locale, state);
                        view! {
                            <span class=format!("pill {class}") title=language_name(locale, &code)>
                                {label}
                            </span>
                        }
                    }}
                </span>
            }
        })
        .collect_view();
    let topics =
        (!topics.is_empty()).then(|| view! { <span class="t-sub">{topics.join(" · ")}</span> });

    view! {
        <tr>
            <td class="lead">
                <a class="t-title pencil" href=edit>{title.clone()}</a>
                {topics}
            </td>
            <td class="nw">{pills}</td>
            <td>
                <FeatureToggle id=id.clone() title=title.clone() featured changed />
            </td>
            <td class="hide-sm">
                <time class="t-mono" datetime=written.iso()>
                    {move || {
                        let hydrated = hydrated.get();
                        written
                            .shown(hydrated)
                            .day
                            .relative(Moment::now().shown(hydrated).day, i18n.get_locale())
                    }}
                </time>
            </td>
            <td class="end">
                <DeleteArticle id title hidden changed />
            </td>
        </tr>
    }
}

/// Puts the article forward on the home page, or stops doing so.
#[component]
fn FeatureToggle(
    id: String,
    title: String,
    featured: bool,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let id = StoredValue::new(id);
    let title = StoredValue::new(title);
    let toggle = move |_| {
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            match feature_article(id.get_value(), !featured).await {
                Ok(()) => {
                    let title = title.get_value();
                    toaster.say(if featured {
                        td_string!(locale, filing.unfeatured, title = title).to_string()
                    } else {
                        td_string!(locale, filing.featured_toast, title = title).to_string()
                    });
                }
                Err(_) => toaster.fail(td_string!(locale, filing.failed).to_owned()),
            }
            changed.run(());
        });
    };
    let label = move || {
        let title = title.get_value();
        if featured {
            t_string!(i18n, filing.unfeature_named, title = title).to_string()
        } else {
            t_string!(i18n, filing.feature_named, title = title).to_string()
        }
    };
    view! {
        <Tooltip text=label>
            <button
                type="button"
                class="ghost feature-toggle"
                aria-pressed=featured.to_string()
                aria-label=label
                disabled=move || !hydrated.get()
                on:click=toggle
            >
                <Icon icon=icondata_lu::LuStar />
            </button>
        </Tooltip>
    }
}

/// Removes an article: the row goes at once, and the removal waits for its
/// notification to end, so it can be taken back.
#[component]
fn DeleteArticle(
    id: String,
    title: String,
    hidden: RwSignal<Vec<String>>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let id = StoredValue::new(id);
    let title = StoredValue::new(title);
    let delete = move |_| {
        let locale = i18n.get_locale_untracked();
        let removed = id.get_value();
        hidden.update(|hidden| hidden.push(removed.clone()));
        // The row goes away now: what runs later owns its own copies.
        let show_again = {
            let removed = removed.clone();
            move || hidden.update(|hidden| hidden.retain(|id| *id != removed))
        };
        let act = {
            let show_again = show_again.clone();
            move || {
                spawn_local(async move {
                    if delete_article(removed).await.is_err() {
                        toaster.fail(td_string!(locale, filing.failed).to_owned());
                        show_again();
                    }
                    changed.run(());
                });
            }
        };
        toaster.defer(
            td_string!(locale, filing.deleted, title = title.get_value()).to_string(),
            act,
            show_again,
        );
    };
    view! {
        <span class="row-actions">
            <Tooltip text=move || t_string!(i18n, filing.delete).to_owned()>
                <button
                    type="button"
                    class="ghost danger"
                    aria-label=move || t_string!(i18n, filing.delete_named, title = title.get_value()).to_string()
                    disabled=move || !hydrated.get()
                    on:click=delete
                >
                    <Icon icon=icondata_lu::LuTrash2 />
                </button>
            </Tooltip>
        </span>
    }
}
