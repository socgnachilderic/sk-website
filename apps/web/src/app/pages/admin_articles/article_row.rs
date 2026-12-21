use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::language_name;
use crate::app::pages::shelf::{DeletedOn, ShelfButtons, Shelving};
use crate::app::routes::Detail;
use crate::features::blog::{ArticleLineView, Standing, feature_article};
use crate::features::shelf::ShelfPlace;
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
/// stands, whether the home page puts it forward, when it was last written
/// (or when the trash deletes it), and its moves to the archive or the
/// trash.
#[component]
pub(super) fn ArticleRow(
    line: ArticleLineView,
    shelving: Shelving,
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
        place,
        deleted_at,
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

    // What is in the trash is left alone: it is restored before it is opened.
    let heading = if place == ShelfPlace::Trashed {
        view! { <span class="t-title">{title.clone()}</span> }.into_any()
    } else {
        view! { <a class="t-title pencil" href=edit>{title.clone()}</a> }.into_any()
    };
    let when = match deleted_at {
        Some(deleted) => view! { <DeletedOn deleted /> }.into_any(),
        None => view! {
            <time class="t-mono" datetime=written.iso()>
                {move || {
                    let hydrated = hydrated.get();
                    written
                        .shown(hydrated)
                        .day
                        .relative(Moment::now().shown(hydrated).day, i18n.get_locale())
                }}
            </time>
        }
        .into_any(),
    };
    let star = (place == ShelfPlace::Current)
        .then(|| view! { <FeatureToggle id=id.clone() title=title.clone() featured changed /> });

    view! {
        <tr>
            <td class="lead">
                {heading}
                {topics}
            </td>
            <td class="nw">{pills}</td>
            <td>{star}</td>
            <td class="hide-sm">{when}</td>
            <td class="end">
                <span class="row-actions">
                    <ShelfButtons shelving id name=title place />
                </span>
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
