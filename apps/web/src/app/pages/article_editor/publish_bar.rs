use leptos::prelude::*;
use leptos::task::spawn_local;

use super::autosave::Version;
use crate::features::blog::{Standing, publish_article};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::Toaster;
use crate::shared::error::AppError;
use crate::shared::i18n::{Date, Moment};

/// Where publishing stands, and the buttons that change it. Publishing
/// saves what waits first, so readers get the text on screen.
#[component]
pub(super) fn PublishBar(
    version: Version,
    /// The day the version was first published, if it was.
    published: Option<Date>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let published = RwSignal::new(published);
    let pending = RwSignal::new(false);
    let status = move || {
        let locale = i18n.get_locale();
        let day = published
            .get()
            .map(|day| day.written(locale))
            .unwrap_or_default();

        match version.standing.get() {
            Standing::Draft => td_string!(locale, writing.status_draft).to_owned(),
            Standing::Changed => td_string!(locale, writing.status_changed, date = day).to_string(),
            Standing::Published => {
                td_string!(locale, writing.status_published, date = day).to_string()
            }
        }
    };
    let change = move |publish: bool| {
        pending.set(true);
        spawn_local(async move {
            let ready = !version.dirty() || version.save().await;

            let done = if ready {
                publish_article(
                    version.id.get_value(),
                    version.language.get_value(),
                    publish,
                )
                .await
                .map_err(Some)
            } else {
                Err(None)
            };

            pending.set(false);
            let locale = i18n.get_locale_untracked();

            if let Err(error) = done {
                // What the owner can correct is told; the rest only failed.
                toaster.fail(match error {
                    Some(error @ AppError::Refused(_)) => error.message(locale),
                    _ => td_string!(locale, writing.publish_failed).to_owned(),
                });
                return;
            }

            if publish {
                version.standing.set(Standing::Published);

                if published.get_untracked().is_none() {
                    published.set(Some(Moment::now().utc().day));
                }

                toaster.say(td_string!(locale, writing.published_toast).to_owned());
            } else {
                version.standing.set(Standing::Draft);
                published.set(None);
                toaster.say(td_string!(locale, writing.unpublished_toast).to_owned());
            }
        });
    };

    view! {
        <div class="actions publish-bar">
            <span class="publish-status" class:live=move || version.standing.get() == Standing::Published>
                {status}
            </span>
            {move || (version.standing.get() != Standing::Draft).then(|| view! {
                <button class="btn btn-line" type="button" disabled=move || pending.get() on:click=move |_| change(false)>
                    {move || t_string!(i18n, writing.unpublish)}
                </button>
            })}
            <button
                class="btn"
                type="button"
                disabled=move || pending.get() || !version.saved.get() || version.standing.get() == Standing::Published
                on:click=move |_| change(true)
            >
                {move || {
                    if version.standing.get() == Standing::Draft {
                        t_string!(i18n, writing.publish)
                    } else {
                        t_string!(i18n, writing.publish_changes)
                    }
                }}
            </button>
        </div>
    }
}
