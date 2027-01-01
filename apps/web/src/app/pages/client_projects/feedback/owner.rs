use leptos::prelude::*;

use super::on_day;
use crate::app::pages::client_projects::doing::Doing;
use crate::app::routes::Detail;
use crate::features::clients::{FeedbackView, show_feedback, signed};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::Card;
use crate::shared::hydration::use_hydrated;

/// What the client's people said, each with what may be done of it.
#[component]
pub(super) fn OwnerFeedback(
    project: String,
    feedback: Vec<FeedbackView>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let doing = Doing::new(changed);
    let none = feedback.is_empty();
    view! {
        <Card heading=|locale| td_string!(locale, feedback.received)>
            {none.then(|| view! { <p class="hint">{move || t_string!(i18n, feedback.none)}</p> })}
            <ul class="feedback-list">
                {feedback
                    .into_iter()
                    .map(|given| view! { <Given project=project.clone() given doing /> })
                    .collect_view()}
            </ul>
        </Card>
    }
}

#[component]
fn Given(project: String, given: FeedbackView, doing: Doing) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let FeedbackView {
        id,
        name,
        text,
        language,
        written,
        agreed,
        organisation,
        published,
    } = given;
    let is_shown = published.is_some();
    let page = id.clone();
    let toggle = move |_| {
        let said = if is_shown {
            t_string!(i18n, feedback.hidden_toast)
        } else {
            t_string!(i18n, feedback.published_toast)
        };

        doing.send(
            RwSignal::new(false),
            said,
            show_feedback(project.clone(), id.clone(), !is_shown),
        );
    };
    let written = on_day(
        |locale, day| td_string!(locale, feedback.written_on, day = day).to_string(),
        written,
    );
    let agreement = agreed.map(|at| {
        on_day(
            |locale, day| td_string!(locale, feedback.agreed_on, day = day).to_string(),
            at,
        )
    });

    view! {
        <li>
            <p class="t-sub">
                <strong>{move || signed(Some(&name), i18n.get_locale())}</strong>
                {organisation.map(|organisation| format!(" · {organisation}"))}
                " · "
                {written}
            </p>
            <p class="request-need" lang=language.code()>{text}</p>
            {match agreement {
                Some(agreement) => view! {
                    <p class="t-sub">{agreement}</p>
                    <div class="actions">
                        <button
                            class="btn"
                            class:btn-line=is_shown
                            type="button"
                            disabled=move || doing.pending.get() || !hydrated.get()
                            on:click=toggle
                        >
                            {move || if is_shown {
                                t_string!(i18n, feedback.unpublish)
                            } else {
                                t_string!(i18n, feedback.publish)
                            }}
                        </button>
                        {is_shown
                            .then(|| view! {
                                <a
                                    class="btn btn-line"
                                    href=move || Detail::Testimonial.path(i18n.get_locale(), &page)
                                >
                                    {move || t_string!(i18n, feedback.view)}
                                </a>
                            })}
                    </div>
                }
                    .into_any(),
                None => view! { <p class="hint">{move || t_string!(i18n, feedback.not_agreed)}</p> }
                    .into_any(),
            }}
        </li>
    }
}
