use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::discussion::choose_answer_news;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Card, Checkbox};
use crate::shared::hydration::use_hydrated;

/// Whether to be told by email of the answers under what one commented; kept
/// as soon as it is chosen.
#[component]
pub(super) fn AnswerNewsCard(
    wanted: bool,
    /// Where what was done is told.
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let wanted = RwSignal::new(wanted);
    let sending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let change = move |wants: bool| {
        wanted.set(wants);
        sending.set(true);
        refused.set(None);
        notice.set(None);
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            let kept = choose_answer_news(wants).await;
            sending.try_set(false);

            match kept {
                Ok(()) => {
                    notice.try_set(Some(td_string!(locale, discussion.news_saved).to_owned()));
                }
                Err(error) => {
                    wanted.try_set(!wants);
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };

    view! {
        <Card heading=|locale| td_string!(locale, discussion.news_heading)>
            <fieldset class="news-choices" disabled=move || sending.get() || !hydrated.get()>
                <label>
                    <Checkbox
                        checked=move || wanted.get()
                        mixed=|| false
                        label=move || t_string!(i18n, discussion.news_answers).to_owned()
                        changed=change
                    />
                    <span>{move || t_string!(i18n, discussion.news_answers)}</span>
                </label>
            </fieldset>
            {move || refused.get().map(|refused| view! { <p class="failure" role="alert">{refused}</p> })}
        </Card>
    }
}
