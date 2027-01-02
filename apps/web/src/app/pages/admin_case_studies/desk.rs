use leptos::prelude::*;
use leptos::task::spawn_local;
use sk_document::ContentKind;
use sk_kernel::Visibility;

use super::visibility_pill;
use crate::app::pages::on_demand::{OnDemand, SaveButton, SaveStatus};
use crate::app::routes::{Detail, Page};
use crate::features::document::editor::{BlockEditor, Editing};
use crate::features::portfolio::{CaseStudyEditorView, save_case_study, show_case_study};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Segmented, Tab, Tabs, Toaster};
use crate::shared::error::{AppError, Refusal};
use crate::shared::leave_guard::LeaveConfirm;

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
    let toaster = Toaster::use_toaster();
    let CaseStudyEditorView {
        slug,
        title,
        visibility,
        body,
        drawings,
    } = case_study;
    leaf.set(title.clone());
    let editing = Editing::new(ContentKind::Projects, &body, drawings);
    let saving = OnDemand::new(editing.edits);
    let slug = StoredValue::new(slug);
    let save = Callback::new(move |()| {
        let content = || {
            let body = editing
                .document()
                .map_err(|error| AppError::Refused(Refusal::Rule(error.to_string())))?;
            Ok(save_case_study(slug.get_value(), language, body))
        };
        let done = move || {
            toaster.say(td_string!(i18n.get_locale_untracked(), studies.saved_toast).to_owned());
        };
        saving.save(content, done);
    });

    let tabs = language_tabs(i18n, slug, language);
    let page = slug.with_value(|slug| Detail::CaseStudy.path(language, slug));
    // Another language, the list or any page of the site: asked first.
    let guard = saving.guard();

    view! {
        <header class="page-head article-editor-head">
            <Tabs label=move || t_string!(i18n, studies.languages).to_owned() tabs />
            <div class="actions publish-bar">
                <Readers slug visibility />
                <a class="btn btn-line" href=page target="_blank">{move || t_string!(i18n, studies.view)}</a>
                <SaveButton saving save />
            </div>
        </header>
        <p class="hint article-translating">{move || t_string!(i18n, studies.import_note)}</p>
        <article class="article-sheet" lang=language.code()>
            <header class="article-head">
                <h1 class="editor-title">{title}</h1>
            </header>
            <BlockEditor editing />
        </article>
        <SaveStatus saving />
        <LeaveConfirm guard />
        <a class="more-link" href=move || Page::AdminCaseStudies.path(i18n.get_locale())>
            {move || t_string!(i18n, studies.back)}
        </a>
    }
}

/// Who reads the case study, changed at once. The choice goes back when the
/// server refuses it: a client's agreement may be missing.
#[component]
fn Readers(slug: StoredValue<String>, visibility: Visibility) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let kept = RwSignal::new(visibility);
    let chosen = RwSignal::new(visibility.code().to_owned());
    let options = Signal::derive(move || {
        [
            Visibility::Private,
            Visibility::Restricted,
            Visibility::Public,
        ]
        .map(|visibility| {
            let (label, _) = visibility_pill(i18n.get_locale(), visibility);
            (visibility.code().to_owned(), label.to_owned())
        })
        .to_vec()
    });
    Effect::new(move |_| {
        let Ok(visibility) = chosen.with(|code| code.parse::<Visibility>()) else {
            return;
        };

        if visibility == kept.get_untracked() {
            return;
        }

        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            match show_case_study(slug.get_value(), visibility).await {
                Ok(()) => {
                    kept.try_set(visibility);
                    toaster.say(td_string!(locale, studies.readers_toast).to_owned());
                }
                Err(error) => {
                    if let Some(kept) = kept.try_get_untracked() {
                        chosen.try_set(kept.code().to_owned());
                    }

                    toaster.fail(error.message(locale));
                }
            }
        });
    });
    view! {
        <Segmented
            value=chosen
            options
            label=Signal::derive(move || t_string!(i18n, studies.readers).to_owned())
        />
    }
}
