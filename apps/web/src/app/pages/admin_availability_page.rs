use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::layout::{Section, Workshop};
use crate::features::availability::{
    AvailabilityView, Status, fetch_admin_availabilities, state_availability,
};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;
use crate::shared::hydration::use_hydrated;

/// The owner states their availability for a new position and for a mission.
/// Anyone else is sent to the sign-in page by the server.
#[component]
pub(crate) fn AdminAvailabilityPage() -> impl IntoView {
    let i18n = use_i18n();
    let availabilities = Resource::new(
        move || i18n.get_locale(),
        |lang| fetch_admin_availabilities(lang.code().to_owned()),
    );

    view! {
        <Workshop
            section=Section::Availability
            title=|locale, name| td_string!(locale, admin.availability_title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.availability_heading).to_owned())
                lead=|locale| td_string!(locale, admin.availability_body)
            />
            <Transition>
                {move || Suspend::new(async move {
                    availabilities
                        .await
                        .map(|availabilities| {
                            view! {
                                <div class="cards">
                                    {availabilities
                                        .into_iter()
                                        .map(|availability| view! { <AvailabilityForm availability /> })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .ok()
                })}
            </Transition>
        </Workshop>
    }
}

/// One kind of work: its three statuses, the date it was last stated, and the
/// button that saves it.
#[component]
fn AvailabilityForm(availability: AvailabilityView) -> impl IntoView {
    let i18n = use_i18n();
    let kind = availability.kind;
    let chosen = RwSignal::new(availability.status);
    let updated = RwSignal::new(availability.updated);
    let outcome = RwSignal::new(None::<bool>);
    let pending = RwSignal::new(false);
    let hydrated = use_hydrated();
    let group = format!("availability-{}", kind.code());

    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(status) = chosen.get_untracked() else {
            return;
        };
        pending.set(true);
        spawn_local(async move {
            let result = state_availability(kind.code().to_owned(), status.code().to_owned()).await;
            pending.set(false);
            match result {
                Ok(stated) => {
                    updated.set(stated.updated);
                    outcome.set(Some(true));
                }
                Err(_) => outcome.set(Some(false)),
            }
        });
    };

    view! {
        <form class="card availability-form" on:submit=save>
            <header class="card-head">
                <h2 aria-hidden="true">{move || kind.label(i18n.get_locale())}</h2>
                <span class="card-note">
                    {move || match updated.get() {
                        Some(day) => t_string!(i18n, availability.updated, date = &day.written(i18n.get_locale())).to_string(),
                        None => t_string!(i18n, admin.never_stated).to_owned(),
                    }}
                </span>
            </header>
            <div class="card-body">
            <fieldset>
                <legend class="sr-only">{move || kind.label(i18n.get_locale())}</legend>
                {Status::ALL
                    .into_iter()
                    .map(|status| {
                        let id = format!("{group}-{}", status.code());
                        let target = id.clone();
                        view! {
                            <label class="choice" for=target data-status=status.code()>
                                <input
                                    type="radio"
                                    id=id
                                    name=group.clone()
                                    value=status.code()
                                    prop:checked=move || chosen.get() == Some(status)
                                    on:change=move |_| {
                                        chosen.set(Some(status));
                                        outcome.set(None);
                                    }
                                />
                                <i aria-hidden="true"></i>
                                {move || status.label(i18n.get_locale())}
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
            <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get() || chosen.get().is_none()>
                {move || t_string!(i18n, admin.save)}
            </button>
            <p class="done" role="status">
                {move || match outcome.get() {
                    Some(true) => Some(t_string!(i18n, admin.saved)),
                    _ => None,
                }}
            </p>
            <p class="failure" role="alert">
                {move || match outcome.get() {
                    Some(false) => Some(t_string!(i18n, admin.failed)),
                    _ => None,
                }}
            </p>
            </div>
        </form>
    }
}
