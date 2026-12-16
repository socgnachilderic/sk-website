use leptos::prelude::*;

use super::{AvailabilityResource, AvailabilityView, Status};
use crate::i18n::{t_string, use_i18n};

/// On the home page: the owner's availability, each with its date, and the
/// promise that every proposal is read. Nothing until the owner states one.
#[component]
pub(crate) fn AvailabilityBoard() -> impl IntoView {
    let i18n = use_i18n();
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
                    <section class="availability" aria-label=move || t_string!(i18n, availability.heading)>
                        <ul>
                            {stated
                                .into_iter()
                                .map(|availability| {
                                    let status = availability.status;
                                    let updated = availability.updated;
                                    view! {
                                        <li data-status=status.map(Status::code)>
                                            <i aria-hidden="true"></i>
                                            <span class="kind">{move || availability.kind.label(i18n.get_locale())}</span>
                                            " · "
                                            <b>{move || status.map(|status| status.label(i18n.get_locale()))}</b>
                                            <small>
                                                {move || {
                                                    updated.map(|day| {
                                                        t_string!(i18n, availability.updated, date = &day.written(i18n.get_locale())).to_string()
                                                    })
                                                }}
                                            </small>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <p>{move || t_string!(i18n, availability.every_proposal)}</p>
                    </section>
                })
            })}
        </Suspense>
    }
}
