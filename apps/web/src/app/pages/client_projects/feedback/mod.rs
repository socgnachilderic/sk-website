//! What the client says about the collaboration, and what they agree to show
//! of it: the client writes and agrees, the owner asks and publishes.

mod member;
mod owner;
mod story;
mod study_form;

use leptos::prelude::*;

use self::member::MemberFeedback;
use self::owner::OwnerFeedback;
use self::story::{AskedStory, StoryDesk};
use crate::features::clients::FeedbackDeskView;
use crate::i18n::{Locale, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

#[component]
pub(super) fn Feedback(
    project: String,
    desk: FeedbackDeskView,
    changed: Callback<()>,
) -> impl IntoView {
    let FeedbackDeskView {
        leads,
        feedback,
        story,
        case_study,
    } = desk;

    if leads {
        view! {
            <OwnerFeedback project=project.clone() feedback changed />
            <StoryDesk project story case_study changed />
        }
        .into_any()
    } else {
        view! {
            <MemberFeedback project=project.clone() given=feedback.into_iter().next() changed />
            // Nothing to answer until the owner asks.
            {story.map(|story| view! { <AskedStory project story changed /> })}
        }
        .into_any()
    }
}

/// A day said in a sentence, in the reader's own time once the page is live.
fn on_day(say: fn(Locale, &str) -> String, at: Moment) -> impl Fn() -> String + Clone {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    move || {
        let locale = i18n.get_locale();
        let day = at.shown(hydrated.get()).day.written(locale);
        say(locale, &day)
    }
}
