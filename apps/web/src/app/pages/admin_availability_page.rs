use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::availability::{
    AvailabilityView, Status, fetch_admin_availabilities, state_availability,
};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::{fill, use_lang, use_messages};

/// The owner states their availability for a new position and for a mission.
/// Anyone else is sent to the sign-in page by the server.
#[component]
pub(crate) fn AdminAvailabilityPage() -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let availabilities = Resource::new(
        move || lang.get(),
        |lang| fetch_admin_availabilities(lang.code().to_owned()),
    );

    view! {
        <Desk title=|t| t.admin.availability_title sheet=|t| t.admin.sheet>
            <section class="panel">
                <h1>{move || t.get().admin.availability_heading}</h1>
                <p>{move || t.get().admin.availability_body}</p>
                <a class="back" href=move || Page::Account.path(lang.get())>
                    {move || t.get().admin.back_to_account}
                </a>
            </section>
            <Suspense>
                {move || Suspend::new(async move {
                    availabilities
                        .await
                        .map(|availabilities| {
                            availabilities
                                .into_iter()
                                .map(|availability| view! { <AvailabilityForm availability /> })
                                .collect_view()
                        })
                        .ok()
                })}
            </Suspense>
        </Desk>
    }
}

/// One kind of work: its three statuses, the date it was last stated, and the
/// button that saves it.
#[component]
fn AvailabilityForm(availability: AvailabilityView) -> impl IntoView {
    let t = use_messages();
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
        <form class="panel availability-form" on:submit=save>
            <fieldset>
                <legend>{move || kind.label(t.get())}</legend>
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
                                {move || status.label(t.get())}
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
            <p class="hint">
                {move || match updated.get() {
                    Some(day) => fill(t.get().availability.updated, "date", &day.written(t.get())),
                    None => t.get().admin.never_stated.to_owned(),
                }}
            </p>
            <button class="btn" type="submit" disabled=move || pending.get() || !hydrated.get() || chosen.get().is_none()>
                {move || t.get().admin.save}
            </button>
            <p class="done" role="status">
                {move || match outcome.get() {
                    Some(true) => Some(t.get().admin.saved),
                    _ => None,
                }}
            </p>
            <p class="failure" role="alert">
                {move || match outcome.get() {
                    Some(false) => Some(t.get().admin.failed),
                    _ => None,
                }}
            </p>
        </form>
    }
}
