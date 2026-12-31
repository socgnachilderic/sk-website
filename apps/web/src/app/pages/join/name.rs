use leptos::prelude::*;

use crate::app::routes::Page;
use crate::features::account::Join;
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::Alert;

/// The last step: the name the account is created with.
#[component]
pub(super) fn NameForm(email: String, first_name: String, last_name: String) -> impl IntoView {
    let i18n = use_i18n();
    let join = ServerAction::<Join>::new();
    let failure = Signal::derive(move || {
        join.value().with(|value| match value {
            Some(Err(error)) => Some(error.message(i18n.get_locale())),
            _ => None,
        })
    });
    Effect::new(move |_| {
        if join.value().with(|value| matches!(value, Some(Ok(())))) {
            // A full load: every resource follows the new session.
            browser::go_to(&Page::Account.path(i18n.get_locale_untracked()));
        }
    });

    view! {
        <section class="access-notice client-door">
            <div class="door-told">
                <h1>{move || t_string!(i18n, join.name_heading)}</h1>
                <p>{move || t_string!(i18n, join.name_lead, email = &email).to_string()}</p>
            </div>
            <div class="door-asks">
                <ActionForm action=join attr:class="modal-form">
                    <input type="hidden" name="language" value=move || i18n.get_locale().to_string() />
                    <div class="field">
                        <label for="join-first-name">{move || t_string!(i18n, join.first_name)}</label>
                        <input
                            id="join-first-name"
                            name="first_name"
                            required
                            maxlength="80"
                            autocomplete="given-name"
                            value=first_name
                        />
                    </div>
                    <div class="field">
                        <label for="join-last-name">{move || t_string!(i18n, join.last_name)}</label>
                        <input
                            id="join-last-name"
                            name="last_name"
                            required
                            maxlength="80"
                            autocomplete="family-name"
                            value=last_name
                        />
                    </div>
                    <div class="actions">
                        <button class="btn" type="submit" disabled=move || join.pending().get()>
                            {move || t_string!(i18n, join.create)}
                        </button>
                    </div>
                </ActionForm>
                <Alert message=failure />
            </div>
        </section>
    }
}
