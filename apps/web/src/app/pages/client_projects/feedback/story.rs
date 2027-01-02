use leptos::prelude::*;

use super::on_day;
use super::study_form::StudyPanel;
use crate::app::pages::client_projects::doing::Doing;
use crate::app::routes::Detail;
use crate::features::clients::{StoryAnswerView, StoryView, answer_story, ask_story, signed};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, Card, ConfirmDialog};
use crate::shared::hydration::use_hydrated;

/// What was answered, by whom and when.
#[component]
fn Answered(answer: StoryAnswerView) -> impl IntoView {
    let i18n = use_i18n();

    let said = if answer.agreed {
        on_day(
            |locale, day| td_string!(locale, feedback.story_agreed, day = day).to_string(),
            answer.at,
        )
    } else {
        on_day(
            |locale, day| td_string!(locale, feedback.story_declined, day = day).to_string(),
            answer.at,
        )
    };

    let by = answer.by;
    view! {
        <p role="note">
            <strong>{said}</strong>
            " · "
            {move || signed(by.as_deref(), i18n.get_locale())}
        </p>
    }
}

/// The client's side: agreeing to a case study, with the words to keep out
/// of it, and changing their mind.
#[component]
pub(super) fn AskedStory(
    project: String,
    story: StoryView,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let doing = Doing::new(changed);
    let project = StoredValue::new(project);
    let withdrawing = RwSignal::new(false);
    let kept = RwSignal::new(story.kept_private.join("\n"));
    let agreed = story.answer.as_ref().is_some_and(|answer| answer.agreed);
    let declined = story.answer.as_ref().is_some_and(|answer| !answer.agreed);
    let agree = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        doing.send(
            RwSignal::new(true),
            t_string!(i18n, feedback.story_agreed_toast),
            answer_story(project.get_value(), true, kept.get_untracked()),
        );
    };
    let decline = Callback::new(move |()| {
        doing.send(
            withdrawing,
            t_string!(i18n, feedback.story_declined_toast),
            answer_story(project.get_value(), false, String::new()),
        );
    });
    let busy = move || doing.pending.get() || !hydrated.get();

    view! {
        <Card heading=|locale| td_string!(locale, feedback.story)>
            <p>{move || t_string!(i18n, feedback.story_lead)}</p>
            {story.answer.map(|answer| view! { <Answered answer /> })}
            <form on:submit=agree>
                <div class="field">
                    <label for="kept-private">{move || t_string!(i18n, feedback.kept_private)}</label>
                    <textarea
                        id="kept-private"
                        rows="4"
                        aria-describedby="kept-private-hint"
                        prop:value=move || kept.get()
                        on:input=move |event| kept.set(event_target_value(&event))
                    >{kept.get_untracked()}</textarea>
                    <p class="hint" id="kept-private-hint">
                        {move || t_string!(i18n, feedback.kept_private_hint)}
                    </p>
                </div>
                <Alert message=doing.refused />
                <div class="actions">
                    <button class="btn" type="submit" disabled=busy>
                        {move || if agreed {
                            t_string!(i18n, feedback.save)
                        } else {
                            t_string!(i18n, feedback.story_agree)
                        }}
                    </button>
                    {(!declined)
                        .then(|| view! {
                            <button
                                class="btn btn-line"
                                type="button"
                                aria-haspopup="dialog"
                                disabled=busy
                                on:click=move |_| withdrawing.set(true)
                            >
                                {move || if agreed {
                                    t_string!(i18n, feedback.story_withdraw)
                                } else {
                                    t_string!(i18n, feedback.story_decline)
                                }}
                            </button>
                        })}
                </div>
            </form>
        </Card>
        <ConfirmDialog
            open=withdrawing
            id="decline-story"
            title=Signal::derive(move || t_string!(i18n, feedback.story_decline_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, feedback.story_decline_lead).to_owned())
            confirm=Signal::derive(move || {
                if agreed {
                    t_string!(i18n, feedback.story_withdraw)
                } else {
                    t_string!(i18n, feedback.story_decline)
                }
                .to_owned()
            })
            assurance=Signal::stored(Assurance::Answer)
            confirmed=decline
        />
    }
}

/// The owner's side: asking, then writing the case study once the client
/// agreed.
#[component]
pub(super) fn StoryDesk(
    project: String,
    story: Option<StoryView>,
    /// The case study already drawn from the project.
    case_study: Option<String>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let doing = Doing::new(changed);
    let drafting = RwSignal::new(false);
    let held = StoredValue::new(project.clone());
    let ask = move |_| {
        doing.send(
            RwSignal::new(false),
            t_string!(i18n, feedback.story_asked_toast),
            ask_story(held.get_value()),
        );
    };
    let busy = move || doing.pending.get() || !hydrated.get();
    let asked = story.as_ref().map(|story| story.asked);
    let answer = story.as_ref().and_then(|story| story.answer.clone());
    let agreed = answer.as_ref().is_some_and(|answer| answer.agreed);
    let waits = asked.is_some() && answer.is_none();
    let kept = story.map(|story| story.kept_private).unwrap_or_default();

    view! {
        <Card heading=|locale| td_string!(locale, feedback.story)>
            <p class="hint">{move || t_string!(i18n, feedback.story_desk_lead)}</p>
            {asked
                .filter(|_| waits)
                .map(|at| {
                    let said = on_day(
                        |locale, day| td_string!(locale, feedback.story_asked, day = day).to_string(),
                        at,
                    );
                    view! { <p role="note"><strong>{said}</strong></p> }
                })}
            {answer.map(|answer| view! { <Answered answer /> })}
            {(!kept.is_empty())
                .then(|| view! {
                    <p>{move || t_string!(i18n, feedback.kept_out)}</p>
                    <ul class="kept-out">
                        {kept.into_iter().map(|words| view! { <li>{words}</li> }).collect_view()}
                    </ul>
                })}
            <div class="actions">
                {(!agreed && !waits)
                    .then(|| view! {
                        <button class="btn" type="button" disabled=busy on:click=ask>
                            {move || t_string!(i18n, feedback.story_ask)}
                        </button>
                    })}
                {match case_study {
                    Some(slug) => view! {
                        <a
                            class="btn btn-line"
                            href=move || Detail::AdminCaseStudy.path(i18n.get_locale(), &slug)
                        >
                            {move || t_string!(i18n, feedback.story_open)}
                        </a>
                    }
                        .into_any(),
                    None if agreed => view! {
                        <button
                            class="btn"
                            type="button"
                            aria-haspopup="dialog"
                            disabled=busy
                            on:click=move |_| drafting.set(true)
                        >
                            {move || t_string!(i18n, feedback.story_begin)}
                        </button>
                    }
                        .into_any(),
                    None => ().into_any(),
                }}
            </div>
        </Card>
        {agreed.then(|| view! { <StudyPanel open=drafting project /> })}
    }
}
