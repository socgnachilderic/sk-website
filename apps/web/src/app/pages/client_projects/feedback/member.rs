use leptos::prelude::*;

use super::on_day;
use crate::app::pages::client_projects::doing::Doing;
use crate::features::clients::{FeedbackEntry, FeedbackView, give_feedback, remove_feedback};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Assurance, Card, Checkbox, ConfirmDialog, Segmented};
use crate::shared::hydration::use_hydrated;

/// What a member thinks of the collaboration, in their words, and whether
/// they agree to it being published: two separate things, and the second
/// is never ticked for them.
#[component]
pub(super) fn MemberFeedback(
    project: String,
    given: Option<FeedbackView>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let doing = Doing::new(changed);
    let project = StoredValue::new(project);
    let removing = RwSignal::new(false);
    let known = given.as_ref();
    let text = RwSignal::new(known.map(|given| given.text.clone()).unwrap_or_default());
    let agrees = RwSignal::new(known.is_some_and(|given| given.agreed.is_some()));
    let shows = RwSignal::new(known.is_some_and(|given| given.organisation.is_some()));
    let language = RwSignal::new(
        known
            .map_or_else(|| i18n.get_locale_untracked(), |given| given.language)
            .code()
            .to_owned(),
    );
    let was_given = given.is_some();
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let agrees = agrees.get_untracked();
        let entry = FeedbackEntry {
            text: text.get_untracked(),
            language: language
                .with_untracked(|code| code.parse().ok())
                .unwrap_or_else(|| i18n.get_locale_untracked()),
            agrees,
            shows_organisation: agrees && shows.get_untracked(),
        };
        // Its own refusals are told under the form, not in a toast.
        doing.send(
            RwSignal::new(true),
            t_string!(i18n, feedback.sent_toast),
            give_feedback(project.get_value(), entry),
        );
    };
    let remove = Callback::new(move |()| {
        doing.send(
            removing,
            t_string!(i18n, feedback.removed_toast),
            remove_feedback(project.get_value()),
        );
    });
    let idle = move || hydrated.get() && !doing.pending.get();

    view! {
        <Card heading=|locale| td_string!(locale, feedback.yours)>
            <p class="hint">{move || t_string!(i18n, feedback.yours_lead)}</p>
            {given.map(|given| view! { <Where given /> })}
            <form on:submit=send>
                <Words text language />
                <Consent agrees shows />
                <Alert message=doing.refused />
                <div class="actions">
                    <button class="btn" type="submit" disabled=move || !idle()>
                        {move || if was_given {
                            t_string!(i18n, feedback.save)
                        } else {
                            t_string!(i18n, feedback.send)
                        }}
                    </button>
                    {was_given
                        .then(|| view! {
                            <button
                                class="btn btn-line danger"
                                type="button"
                                aria-haspopup="dialog"
                                disabled=move || !idle()
                                on:click=move |_| removing.set(true)
                            >
                                {move || t_string!(i18n, feedback.remove)}
                            </button>
                        })}
                </div>
            </form>
        </Card>
        <ConfirmDialog
            open=removing
            id="remove-feedback"
            title=Signal::derive(move || t_string!(i18n, feedback.remove_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, feedback.remove_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, feedback.remove).to_owned())
            assurance=Signal::stored(Assurance::Answer)
            danger=true
            confirmed=remove
        />
    }
}

/// What they say, and the language they say it in.
#[component]
fn Words(text: RwSignal<String>, language: RwSignal<String>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="field">
            <label for="feedback-text">{move || t_string!(i18n, feedback.text)}</label>
            <textarea
                id="feedback-text"
                rows="6"
                maxlength="2000"
                required
                prop:value=move || text.get()
                on:input=move |event| text.set(event_target_value(&event))
            >{text.get_untracked()}</textarea>
        </div>
        <div class="field">
            <span class="field-label">{move || t_string!(i18n, feedback.language)}</span>
            <Segmented
                value=language
                options=Locale::choices(i18n)
                label=Signal::derive(move || t_string!(i18n, feedback.language).to_owned())
            />
        </div>
    }
}

/// The agreement to publish, then the organisation's name, asked only once
/// they agree.
#[component]
fn Consent(agrees: RwSignal<bool>, shows: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    view! {
        <fieldset class="news-choices" disabled=move || !hydrated.get()>
            <label>
                <Checkbox
                    checked=move || agrees.get()
                    mixed=|| false
                    label=move || t_string!(i18n, feedback.agree).to_owned()
                    changed=move |ticked| agrees.set(ticked)
                />
                <span>{move || t_string!(i18n, feedback.agree)}</span>
            </label>
            <Show when=move || agrees.get()>
                <label>
                    <Checkbox
                        checked=move || shows.get()
                        mixed=|| false
                        label=move || t_string!(i18n, feedback.show_organisation).to_owned()
                        changed=move |ticked| shows.set(ticked)
                    />
                    <span>{move || t_string!(i18n, feedback.show_organisation)}</span>
                </label>
            </Show>
        </fieldset>
        <p class="hint">{move || t_string!(i18n, feedback.agree_hint)}</p>
    }
}

/// Where what they said stands: kept between them and the owner, waiting
/// for the owner, or on the site.
#[component]
fn Where(given: FeedbackView) -> impl IntoView {
    let said = match (given.published, given.agreed) {
        (Some(at), _) => on_day(
            |locale, day| td_string!(locale, feedback.is_published, day = day).to_string(),
            at,
        ),
        (None, Some(at)) => on_day(
            |locale, day| td_string!(locale, feedback.is_agreed, day = day).to_string(),
            at,
        ),
        (None, None) => on_day(
            |locale, day| td_string!(locale, feedback.is_private, day = day).to_string(),
            given.written,
        ),
    };

    view! { <p role="note"><strong>{said}</strong></p> }
}
