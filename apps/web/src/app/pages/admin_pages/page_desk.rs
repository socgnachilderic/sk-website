use leptos::prelude::*;
use leptos::task::spawn_local;
use sk_document::ContentKind;

use crate::app::pages::on_demand::{OnDemand, SaveButton, SaveStatus};
use crate::app::routes::Detail;
use crate::features::document::editor::{BlockEditor, Editing, PlainField};
use crate::features::site_pages::{PageEditorView, SiteCopy, publish_page, save_page};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Tab, Tabs, Toaster};
use crate::shared::error::{AppError, Refusal};
use crate::shared::hydration::use_hydrated;
use crate::shared::leave_guard::LeaveConfirm;

/// One language of a page on a sheet like its published one. Saved on
/// demand: once the page is published, its text is live.
#[component]
pub(super) fn PageDesk(
    page: PageEditorView,
    language: Locale,
    /// Called once the page is published or withdrawn.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let PageEditorView {
        line,
        title,
        lede,
        body,
    } = page;
    let written = line.page;
    // Told in one more language once saved, the page may be published.
    let first_text = !line.languages.contains(&language);
    let editing = Editing::new(ContentKind::Pages, &body, Vec::new());
    let title = RwSignal::new(title);
    let lede = RwSignal::new(lede);
    let head_edits = RwSignal::new(0_u32);
    Effect::new(move |opened: Option<()>| {
        title.track();
        lede.track();

        if opened.is_some() {
            head_edits.update(|edits| *edits += 1);
        }
    });
    let saving = OnDemand::new(Signal::derive(move || {
        head_edits.get().wrapping_add(editing.edits.get())
    }));
    let save = Callback::new(move |()| {
        let content = || {
            let body = editing
                .document()
                .map_err(|error| AppError::Refused(Refusal::Rule(error.to_string())))?;
            Ok(save_page(
                written,
                language,
                title.get_untracked(),
                lede.get_untracked(),
                body,
            ))
        };
        let done = move || {
            toaster.say(td_string!(i18n.get_locale_untracked(), pages.saved).to_owned());

            if first_text {
                changed.run(());
            }
        };
        saving.save(content, done);
    });
    let guard = saving.guard();
    let tabs = Locale::ALL
        .into_iter()
        .map(|lang| Tab {
            href: Signal::derive(move || {
                Detail::AdminPage.path_in_text(i18n.get_locale(), written.code(), lang)
            }),
            label: Signal::derive(move || lang.named_in(i18n.get_locale()).to_owned()),
            count: Signal::stored(None),
            current: lang == language,
        })
        .collect();

    view! {
        <header class="page-head article-editor-head">
            <Tabs label=move || t_string!(i18n, entry.languages).to_owned() tabs />
            <div class="actions publish-bar">
                <Publication line=line.clone() saving changed />
                <SaveButton saving save />
            </div>
        </header>
        {(!line.is_told()).then(|| view! {
            <p class="hint article-translating">{move || t_string!(i18n, pages.untold)}</p>
        })}
        <article class="article-sheet" lang=language.code()>
            <header class="article-head">
                <PlainField
                    value=title
                    class="editor-title"
                    heading=true
                    placeholder=Signal::derive(move || t_string!(i18n, writing.title_placeholder))
                    enter=Callback::new(|()| ())
                />
                <PlainField
                    value=lede
                    class="article-lede editor-summary"
                    placeholder=Signal::derive(move || t_string!(i18n, pages.lede_placeholder))
                    enter=Callback::new(|()| ())
                />
            </header>
            <BlockEditor editing />
        </article>
        <SaveStatus saving />
        <LeaveConfirm guard />
    }
}

/// Whether readers find the page, and the button that changes it.
#[component]
fn Publication(
    line: crate::features::site_pages::PageLineView,
    saving: OnDemand,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let copy = SiteCopy::use_copy();
    let pending = RwSignal::new(false);
    let told = line.is_told();
    let published = line.published;
    let page = line.page;
    let publish = move |_| {
        pending.set(true);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();

            match publish_page(page, !published).await {
                Ok(()) if published => {
                    toaster.say(td_string!(locale, pages.withdrawn_toast).to_owned());
                }
                Ok(()) => toaster.say(td_string!(locale, pages.published_toast).to_owned()),
                Err(error) => toaster.fail(error.message(locale)),
            }

            // The footer links to the published pages.
            copy.refresh().await;
            changed.run(());
            pending.try_set(false);
        });
    };
    view! {
        <span class="publish-status" class:live=published>
            {move || if published {
                t_string!(i18n, pages.online)
            } else {
                t_string!(i18n, pages.draft)
            }}
        </span>
        {published.then(|| view! {
            <a class="btn btn-line" href=move || page.page().path(i18n.get_locale()) target="_blank">
                {move || t_string!(i18n, entry.view)}
            </a>
        })}
        // Publishing draws the page again: what is not saved goes first.
        <button
            class="btn btn-line"
            type="button"
            disabled=move || !hydrated.get() || pending.get() || !told || saving.changed()
            on:click=publish
        >
            {move || if published {
                t_string!(i18n, pages.withdraw)
            } else {
                t_string!(i18n, pages.publish)
            }}
        </button>
    }
}
