use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::routes::Page;
use crate::features::invitations::{EntryView, use_entry};
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;

/// Signing in with the link opened in this browser: one click spends it.
/// Without one, the way to ask for a new link.
#[component]
pub(crate) fn EntryPanel(
    entry: Option<EntryView>,
    /// The owner's name.
    owner: String,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let open = move |_| {
        pending.set(true);
        spawn_local(async move {
            // A full load: the header and every resource follow the new
            // session.
            if let Ok(path) = use_entry().await {
                browser::go_to(&path);
            } else {
                pending.set(false);
                failed.set(true);
            }
        });
    };

    match entry {
        Some(entry) => {
            let EntryView {
                first_name,
                invitation,
            } = entry;
            let tracked = owner.clone();
            view! {
                <section class="access-notice entry-panel">
                    <h1>{move || t_string!(i18n, presentation.entry_heading, name = &first_name).to_string()}</h1>
                    <p>
                        {move || {
                            if invitation {
                                t_string!(i18n, presentation.entry_invitation, name = &owner).to_string()
                            } else {
                                t_string!(i18n, presentation.entry_sign_in).to_owned()
                            }
                        }}
                    </p>
                    <button class="btn" type="button" disabled=move || pending.get() || !hydrated.get() on:click=open>
                        {move || {
                            if invitation {
                                t_string!(i18n, presentation.entry_open)
                            } else {
                                t_string!(i18n, presentation.entry_continue)
                            }
                        }}
                    </button>
                    <p class="failure" role="alert">
                        {move || failed.get().then(|| t_string!(i18n, presentation.entry_failed))}
                    </p>
                    {invitation.then(|| view! {
                        <p class="hint">{move || t_string!(i18n, presentation.tracking_note, name = &tracked).to_string()}</p>
                    })}
                </section>
            }
                .into_any()
        }
        None => view! {
            <section class="access-notice">
                <h1>{move || t_string!(i18n, presentation.sign_in_heading)}</h1>
                <p>{move || t_string!(i18n, presentation.sign_in_body)}</p>
                <a class="btn" href=move || format!("{}?entry=ask", Page::SignIn.path(i18n.get_locale()))>
                    {move || t_string!(i18n, presentation.sign_in_link)}
                </a>
            </section>
        }
            .into_any(),
    }
}
