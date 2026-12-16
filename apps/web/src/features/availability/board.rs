use leptos::prelude::*;

use super::{AvailabilityResource, AvailabilityView, Status};
use crate::shared::i18n::{fill, use_messages};

/// On the home page: the owner's availability, each with its date, and the
/// promise that every proposal is read. Nothing until the owner states one.
#[component]
pub(crate) fn AvailabilityBoard() -> impl IntoView {
    let t = use_messages();
    let resource = expect_context::<AvailabilityResource>();

    view! {
        <Suspense>
            {move || Suspend::new(async move {
                let stated: Vec<AvailabilityView> = resource
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|availability| availability.status.is_some())
                    .collect();
                (!stated.is_empty()).then(|| view! {
                    <section class="availability" aria-label=move || t.get().availability.heading>
                        <ul>
                            {stated
                                .into_iter()
                                .map(|availability| {
                                    let status = availability.status;
                                    let updated = availability.updated;
                                    view! {
                                        <li data-status=status.map(Status::code)>
                                            <i aria-hidden="true"></i>
                                            <span class="kind">{move || availability.kind.label(t.get())}</span>
                                            " · "
                                            <b>{move || status.map(|status| status.label(t.get()))}</b>
                                            <small>
                                                {move || {
                                                    updated.map(|day| {
                                                        fill(t.get().availability.updated, "date", &day.written(t.get()))
                                                    })
                                                }}
                                            </small>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <p>{move || t.get().availability.every_proposal}</p>
                    </section>
                })
            })}
        </Suspense>
    }
}
