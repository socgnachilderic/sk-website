use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::routes::Page;
use crate::features::account::{MY_DATA_PATH, delete_account};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::{Alert, Assurance, Card, ConfirmDialog};
use crate::shared::hydration::use_hydrated;

/// A copy of what the site keeps about someone, and the way out. The
/// owner's account has none.
#[component]
pub(super) fn MyDataCard(email: String, is_owner: bool) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Card heading=|locale| td_string!(locale, account.data_heading)>
            <p class="hint">{move || t_string!(i18n, account.data_body)}</p>
            <div class="actions">
                <a class="btn btn-line" href=MY_DATA_PATH rel="external" download>
                    {move || t_string!(i18n, account.download_data)}
                </a>
                {(!is_owner).then(|| view! { <Leave email /> })}
            </div>
        </Card>
    }
}

#[component]
fn Leave(email: String) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let open = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let failure = RwSignal::new(None::<String>);
    let typed = email.clone();
    let confirmed = Callback::new(move |()| {
        let email = email.clone();
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();

            match delete_account(email).await {
                // A full load: nothing of the session is left.
                Ok(()) => browser::go_to(&Page::Home.path(locale)),
                Err(error) => {
                    pending.set(false);
                    failure.set(Some(error.message(locale)));
                }
            }
        });
    });

    view! {
        <button
            class="btn btn-line danger"
            type="button"
            aria-haspopup="dialog"
            disabled=move || pending.get() || !hydrated.get()
            on:click=move |_| open.set(true)
        >
            {move || t_string!(i18n, account.delete)}
        </button>
        <Alert message=failure />
        <ConfirmDialog
            open
            id="delete-account"
            title=Signal::derive(move || t_string!(i18n, account.delete_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, account.delete_lead).to_owned())
            confirm=Signal::derive(move || t_string!(i18n, account.delete).to_owned())
            assurance=Signal::stored(Assurance::Typed(typed))
            danger=true
            confirmed
        />
    }
}
