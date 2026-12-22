use leptos::prelude::*;
use leptos::task::spawn_local;

use super::visibility_pill;
use crate::app::routes::{Detail, Page};
use crate::features::document::editor::{BlockEditor, Editing};
use crate::features::portfolio::{CaseStudyEditorView, save_case_study};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Tab, Tabs, Toaster};
use crate::shared::error::{AppError, Refusal};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;
use crate::shared::leave_guard::{LeaveConfirm, LeaveGuard};

/// Where saving stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Saving {
    /// Nothing written since it was opened or saved.
    Clean,
    /// Changes readers do not have yet.
    Changed,
    Pending,
    Saved(Moment),
    Failed(AppError),
}

/// A tab per language of the case study, each with its own text.
fn language_tabs(
    i18n: leptos_i18n::I18nContext<Locale>,
    slug: StoredValue<String>,
    current: Locale,
) -> Vec<Tab> {
    Locale::ALL
        .into_iter()
        .map(|lang| Tab {
            href: Signal::derive(move || {
                slug.with_value(|slug| {
                    Detail::AdminCaseStudy.path_in_text(i18n.get_locale(), slug, lang)
                })
            }),
            label: Signal::derive(move || lang.named_in(i18n.get_locale()).to_owned()),
            count: Signal::stored(None),
            current: lang == current,
        })
        .collect()
}

/// One language of a case study's text on a sheet like its page, the
/// button that puts it live, and a tab per language.
#[component]
pub(super) fn CaseStudyDesk(
    case_study: CaseStudyEditorView,
    language: Locale,
    /// The end of the breadcrumb.
    leaf: RwSignal<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let CaseStudyEditorView {
        slug,
        title,
        visibility,
        body,
        drawings,
    } = case_study;
    leaf.set(title.clone());
    let editing = Editing::new(&body, drawings);
    let status = RwSignal::new(Saving::Clean);
    // The count of edits last saved: any other count is a change.
    let saved_edits = RwSignal::new(editing.edits.get_untracked());
    Effect::new(move |_| {
        let edits = editing.edits.get();
        if edits != saved_edits.get_untracked() && status.get_untracked() != Saving::Pending {
            status.set(Saving::Changed);
        }
    });
    let slug = StoredValue::new(slug);
    let save = move || {
        if !matches!(status.get_untracked(), Saving::Changed | Saving::Failed(_)) {
            return;
        }
        let body = match editing.document() {
            Ok(body) => body,
            Err(error) => {
                let refused = AppError::Refused(Refusal::Rule(error.to_string()));
                status.set(Saving::Failed(refused));
                return;
            }
        };
        let edits = editing.edits.get_untracked();
        status.set(Saving::Pending);
        spawn_local(async move {
            match save_case_study(slug.get_value(), language, body).await {
                Ok(()) => {
                    saved_edits.set(edits);
                    // Typed while it was sent: still a change.
                    if editing.edits.get_untracked() == edits {
                        status.set(Saving::Saved(Moment::now()));
                    } else {
                        status.set(Saving::Changed);
                    }
                    toaster.say(
                        td_string!(i18n.get_locale_untracked(), studies.saved_toast).to_owned(),
                    );
                }
                Err(error) => status.set(Saving::Failed(error)),
            }
        });
    };
    // Ctrl/⌘ S saves, wherever the focus is.
    let shortcut = window_event_listener(leptos::ev::keydown, move |event| {
        if (event.ctrl_key() || event.meta_key()) && event.key().eq_ignore_ascii_case("s") {
            event.prevent_default();
            save();
        }
    });
    on_cleanup(move || shortcut.remove());

    let tabs = language_tabs(i18n, slug, language);
    let page = slug.with_value(|slug| Detail::CaseStudy.path(language, slug));
    let changed = move || matches!(status.get(), Saving::Changed | Saving::Failed(_));
    // Another language, the list or any page of the site: asked first.
    let guard = LeaveGuard::new(Signal::derive(changed));

    view! {
        <header class="page-head article-editor-head">
            <Tabs label=move || t_string!(i18n, studies.languages).to_owned() tabs />
            <div class="actions publish-bar">
                <span class="publish-status" class:live=move || visibility == sk_kernel::Visibility::Public>
                    {move || visibility_pill(i18n.get_locale(), visibility).0}
                </span>
                <a class="btn btn-line" href=page target="_blank">{move || t_string!(i18n, studies.view)}</a>
                <button
                    class="btn"
                    type="button"
                    aria-keyshortcuts="Control+S Meta+S"
                    disabled=move || !hydrated.get() || !changed()
                    on:click=move |_| save()
                >
                    {move || t_string!(i18n, studies.save)}
                </button>
            </div>
        </header>
        <p class="hint article-translating">{move || t_string!(i18n, studies.import_note)}</p>
        <article class="article-sheet" lang=language.code()>
            <header class="article-head">
                <h1 class="editor-title">{title}</h1>
            </header>
            <BlockEditor editing />
        </article>
        <SaveStatus status />
        <LeaveConfirm guard />
        <a class="more-link" href=move || Page::AdminCaseStudies.path(i18n.get_locale())>
            {move || t_string!(i18n, studies.back)}
        </a>
    }
}

/// Where saving stands, read out when it changes.
#[component]
fn SaveStatus(status: RwSignal<Saving>) -> impl IntoView {
    let i18n = use_i18n();
    let text = move || {
        let locale = i18n.get_locale();
        match status.get() {
            Saving::Clean => String::new(),
            Saving::Changed => td_string!(locale, studies.unsaved).to_owned(),
            Saving::Pending => td_string!(locale, writing.saving).to_owned(),
            Saving::Saved(at) => {
                td_string!(locale, studies.saved, time = at.local().time()).to_string()
            }
            Saving::Failed(error) => {
                td_string!(locale, writing.save_failed, reason = error.message(locale)).to_string()
            }
        }
    };
    view! {
        <p
            class="save-status"
            class:failed=move || matches!(status.get(), Saving::Failed(_))
            role="status"
        >
            {text}
        </p>
    }
}
