use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;

use crate::app::pages::entry::{Entry, EntryField, Form, LanguageSwitch, at, incomplete};
use crate::app::routes::Detail;
use crate::features::portfolio::{StudyEntry, draft_case_study};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Drawer};
use crate::shared::navigation::use_navigator;

/// What a case study needs before its text is written: then the block
/// editor opens on it, a draft only the owner reads.
#[component]
pub(super) fn StudyPanel(open: RwSignal<bool>, project: String) -> impl IntoView {
    let i18n = use_i18n();
    let project = StoredValue::new(project);
    view! {
        <Drawer
            open
            id="draft-case-study"
            title=Signal::derive(move || t_string!(i18n, feedback.story_begin).to_owned())
            lead=Signal::derive(move || t_string!(i18n, feedback.study_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            {move || open.get().then(|| view! { <StudyForm open project=project.get_value() /> })}
        </Drawer>
    }
}

#[component]
fn StudyForm(open: RwSignal<bool>, project: String) -> impl IntoView {
    let i18n = use_i18n();
    let navigate = use_navigator();
    let form = Form::new(
        StudyEntry {
            team: "1".to_owned(),
            ..StudyEntry::default()
        },
        i18n.get_locale_untracked(),
    );
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let locale = i18n.get_locale_untracked();
        let entry = form.values.get_untracked();

        // The other language may lack what this one has: show it.
        if let Some(missing) = entry.missing() {
            form.language.set(missing.code().to_owned());
            refused.set(Some(incomplete(locale, missing)));
            return;
        }

        pending.set(true);
        refused.set(None);
        let project = project.clone();
        spawn_local(async move {
            let drafted = draft_case_study(project, entry).await;
            pending.try_set(false);

            match drafted {
                Ok(slug) => navigate.go(
                    &Detail::AdminCaseStudy.path(locale, &slug),
                    NavigateOptions::default(),
                ),
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };

    view! {
        <form on:submit=send>
            <LanguageSwitch form />
            <StudyWordsFields form />
            <StudyFacts form />
            <Alert message=refused />
            <footer class="side-panel-foot">
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, entry.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, feedback.study_create)}
                </button>
            </footer>
        </form>
    }
}

/// What is said in each language.
#[component]
fn StudyWordsFields(form: Form<StudyEntry>) -> impl IntoView {
    view! {
        <EntryField
            form
            id="study-title"
            label=|locale| td_string!(locale, feedback.study_title)
            place=at(|entry: &mut StudyEntry, locale| &mut entry.words.get_mut(locale).title)
            required=true
            told=true
        />
        <EntryField
            form
            id="study-tagline"
            label=|locale| td_string!(locale, feedback.study_tagline)
            place=at(|entry: &mut StudyEntry, locale| &mut entry.words.get_mut(locale).tagline)
            kind=Entry::Text(2)
            required=true
            told=true
        />
        <EntryField
            form
            id="study-role"
            label=|locale| td_string!(locale, feedback.study_role)
            place=at(|entry: &mut StudyEntry, locale| &mut entry.words.get_mut(locale).role)
            required=true
            told=true
        />
        <EntryField
            form
            id="study-figure"
            label=|locale| td_string!(locale, feedback.study_figure)
            place=at(|entry: &mut StudyEntry, _| &mut entry.figure)
            hint=|locale| td_string!(locale, feedback.study_figure_hint)
            required=true
        />
        <EntryField
            form
            id="study-figure-label"
            label=|locale| td_string!(locale, feedback.study_figure_label)
            place=at(|entry: &mut StudyEntry, locale| &mut entry.words.get_mut(locale).figure_label)
            required=true
            told=true
        />
    }
}

/// What is the same in every language.
#[component]
fn StudyFacts(form: Form<StudyEntry>) -> impl IntoView {
    view! {
        <EntryField
            form
            id="study-technologies"
            label=|locale| td_string!(locale, feedback.study_technologies)
            place=at(|entry: &mut StudyEntry, _| &mut entry.technologies)
            hint=|locale| td_string!(locale, feedback.study_technologies_hint)
            required=true
        />
        <EntryField
            form
            id="study-started"
            label=|locale| td_string!(locale, feedback.study_started)
            place=at(|entry: &mut StudyEntry, _| &mut entry.started)
            kind=Entry::Month
            required=true
        />
        <EntryField
            form
            id="study-ended"
            label=|locale| td_string!(locale, feedback.study_ended)
            place=at(|entry: &mut StudyEntry, _| &mut entry.ended)
            kind=Entry::Month
            hint=|locale| td_string!(locale, feedback.study_ended_hint)
        />
        <EntryField
            form
            id="study-team"
            label=|locale| td_string!(locale, feedback.study_team)
            place=at(|entry: &mut StudyEntry, _| &mut entry.team)
            required=true
        />
        <EntryField
            form
            id="study-slug"
            label=|locale| td_string!(locale, feedback.study_slug)
            place=at(|entry: &mut StudyEntry, _| &mut entry.slug)
            hint=|locale| td_string!(locale, feedback.study_slug_hint)
            required=true
        />
    }
}
