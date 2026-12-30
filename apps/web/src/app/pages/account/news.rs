use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::clients::{NewsTopic, choose_news};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Card, Checkbox};
use crate::shared::hydration::use_hydrated;

/// What to be told of by email about the projects; a choice is kept as soon
/// as it is made.
#[component]
pub(super) fn NewsCard(
    wanted: Vec<NewsTopic>,
    /// Where what was done is told.
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let wanted = RwSignal::new(wanted);
    let sending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let change = move |topic: NewsTopic, wants: bool| {
        let before = wanted.get_untracked();
        wanted.update(|wanted| {
            wanted.retain(|kept| *kept != topic);

            if wants {
                wanted.push(topic);
            }
        });
        sending.set(true);
        refused.set(None);
        notice.set(None);
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            let kept = choose_news(wanted.get_untracked()).await;
            sending.try_set(false);

            match kept {
                Ok(()) => {
                    notice.try_set(Some(td_string!(locale, messages.news_saved).to_owned()));
                }
                Err(error) => {
                    wanted.try_set(before);
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };
    let label = move |topic| match topic {
        NewsTopic::Messages => t_string!(i18n, messages.news_messages),
        NewsTopic::Phases => t_string!(i18n, messages.news_phases),
        NewsTopic::Documents => t_string!(i18n, messages.news_documents),
    };

    view! {
        <Card heading=|locale| td_string!(locale, messages.news_heading)>
            <p class="hint">{move || t_string!(i18n, messages.news_lead)}</p>
            <fieldset class="news-choices" disabled=move || sending.get() || !hydrated.get()>
                {NewsTopic::ALL
                    .map(|topic| {
                        view! {
                            <label>
                                <Checkbox
                                    checked=move || wanted.with(|wanted| wanted.contains(&topic))
                                    mixed=|| false
                                    label=move || label(topic).to_owned()
                                    changed=move |wants| change(topic, wants)
                                />
                                <span>{move || label(topic)}</span>
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
            {move || refused.get().map(|refused| view! { <p class="failure" role="alert">{refused}</p> })}
        </Card>
    }
}
