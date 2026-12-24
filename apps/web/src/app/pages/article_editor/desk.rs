use leptos::prelude::*;
use sk_document::ContentKind;

use super::autosave::{Version, autosave};
use super::filing::Filing;
use super::publish_bar::PublishBar;
use crate::app::routes::{Detail, Page};
use crate::features::blog::{ArticleEditorView, OwnerTopicView, Standing, VersionView};
use crate::features::document::editor::{BlockEditor, Editing};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Tab, Tabs};
use crate::shared::error::AppError;
use crate::shared::saving::Saving;

/// A field of plain text written in place: the title or the summary.
#[component]
fn PlainField(
    value: RwSignal<String>,
    /// The element's class, as the published page draws it.
    class: &'static str,
    placeholder: Signal<&'static str>,
    /// The heading level, for the title; a paragraph otherwise.
    #[prop(optional)]
    heading: bool,
    /// What Enter does instead of a new line.
    enter: Callback<()>,
) -> impl IntoView {
    let initial = value.get_untracked();
    let input = move |event: leptos::ev::Event| {
        use leptos::wasm_bindgen::JsCast;

        if let Some(element) = event
            .current_target()
            .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
        {
            value.set(element.text_content().unwrap_or_default());
        }
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
            enter.run(());
        }
    };

    if heading {
        view! {
            <h1 class=class contenteditable="plaintext-only" data-placeholder=placeholder on:input=input on:keydown=keydown>
                {initial}
            </h1>
        }
        .into_any()
    } else {
        view! {
            <p class=class contenteditable="plaintext-only" data-placeholder=placeholder on:input=input on:keydown=keydown>
                {initial}
            </p>
        }
        .into_any()
    }
}

/// One language of the article, as written, or as a new translation from
/// the other one.
fn version_of(article: &ArticleEditorView, language: Locale) -> (VersionView, bool) {
    if let Some(version) = article
        .versions
        .iter()
        .find(|version| version.language == language)
    {
        return (version.clone(), true);
    }

    let source = article
        .versions
        .first()
        .cloned()
        .expect("an article is told in one language at least");
    (
        VersionView {
            language,
            slug: String::new(),
            standing: Standing::Draft,
            published: None,
            ..source
        },
        false,
    )
}

/// The tabs of the article's languages: each told one, then the others to
/// add.
fn language_tabs(
    i18n: leptos_i18n::I18nContext<Locale>,
    article: &ArticleEditorView,
    current: Locale,
    // Whether the language on screen is told: a new translation is once saved.
    current_saved: RwSignal<bool>,
) -> Vec<Tab> {
    let id = article.id.clone();
    Locale::ALL
        .into_iter()
        .map(|lang| {
            let stored = article
                .versions
                .iter()
                .any(|version| version.language == lang);
            let mine = lang == current;
            let told = move || stored || (mine && current_saved.get());
            let id = id.clone();
            Tab {
                href: Signal::derive(move || {
                    Detail::AdminArticle.path_in_text(i18n.get_locale(), &id, lang)
                }),
                label: Signal::derive(move || {
                    let locale = i18n.get_locale();

                    match (told(), lang) {
                        (true, _) => lang.named_in(locale).to_owned(),
                        (false, Locale::fr) => td_string!(locale, writing.add_fr).to_owned(),
                        (false, Locale::en) => td_string!(locale, writing.add_en).to_owned(),
                    }
                }),
                count: Signal::stored(None),
                current: mine,
            }
        })
        .collect()
}

#[component]
pub(super) fn ArticleDesk(
    article: ArticleEditorView,
    /// Every topic an article may be filed under.
    topics: Result<Vec<OwnerTopicView>, AppError>,
    /// The language asked by the address; the first told one otherwise.
    language: Option<Locale>,
    /// The end of the breadcrumb.
    leaf: RwSignal<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let language = language.unwrap_or(article.versions[0].language);
    let (opened, saved) = version_of(&article, language);
    let editing = Editing::new(ContentKind::Articles, &opened.body, Vec::new());
    let version = Version::new(
        article.id.clone(),
        language,
        (opened.title, opened.summary, opened.slug),
        opened.standing,
        saved,
        editing,
    );
    autosave(version);
    Effect::new(move |_| leaf.set(version.title.get()));
    let tabs = language_tabs(i18n, &article, language, version.saved);
    let address = move || {
        let slug = version.slug.get();
        (!slug.is_empty()).then(|| Detail::Article.path(language, &slug))
    };
    let to_text = Callback::new(move |()| {
        if let Some(first) = editing
            .blocks
            .with_untracked(|blocks| blocks.first().map(|block| block.id))
        {
            editing.place(first, 0, 0);
        }
    });
    let to_summary = Callback::new(move |()| {
        crate::shared::browser::focus(".editor-summary");
    });

    view! {
        <header class="page-head article-editor-head">
            <Tabs label=move || t_string!(i18n, writing.languages).to_owned() tabs />
            <div class="article-editor-actions">
                <Filing id=article.id.clone() topics=article.topics.clone() featured=article.featured known=topics />
                <PublishBar version published=opened.published />
            </div>
        </header>
        {move || (!version.saved.get()).then(|| view! {
            <p class="hint article-translating">{move || t_string!(i18n, writing.translating)}</p>
        })}
        <article class="article-sheet" lang=language.code()>
            <header class="article-head">
                <PlainField
                    value=version.title
                    class="editor-title"
                    heading=true
                    placeholder=Signal::derive(move || t_string!(i18n, writing.title_placeholder))
                    enter=to_summary
                />
                <PlainField
                    value=version.summary
                    class="article-lede editor-summary"
                    placeholder=Signal::derive(move || t_string!(i18n, writing.summary_placeholder))
                    enter=to_text
                />
                <p class="article-dates">
                    <span>{move || t_string!(i18n, writing.address)}</span>
                    {move || address().map(|path| {
                        let shown = path.clone();
                        view! { <a class="t-mono" href=path target="_blank">{shown}</a> }
                    })}
                    {move || (version.standing.get() == Standing::Draft).then(|| view! {
                        <span class="address-note">{move || t_string!(i18n, writing.address_note)}</span>
                    })}
                </p>
            </header>
            <BlockEditor editing />
        </article>
        <SaveStatus version />
        <a class="more-link" href=move || Page::AdminArticles.path(i18n.get_locale())>
            {move || t_string!(i18n, writing.back)}
        </a>
    }
}

/// Where saving stands, read out when it changes.
#[component]
fn SaveStatus(version: Version) -> impl IntoView {
    let i18n = use_i18n();
    let text = move || {
        let locale = i18n.get_locale();

        match version.status.get() {
            Saving::Clean | Saving::Changed => String::new(),
            Saving::Pending => td_string!(locale, writing.saving).to_owned(),
            Saving::Saved(at) => {
                td_string!(locale, writing.saved, time = at.local().time()).to_string()
            }
            Saving::Failed(error) => {
                td_string!(locale, writing.save_failed, reason = error.message(locale)).to_string()
            }
        }
    };
    view! {
        <p
            class="save-status"
            class:failed=move || matches!(version.status.get(), Saving::Failed(_))
            role="status"
        >
            {text}
        </p>
    }
}
