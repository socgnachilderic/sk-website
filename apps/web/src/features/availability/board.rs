use leptos::prelude::*;

use super::model::{capitalized, latest_update};
use super::{AvailabilityResource, AvailabilityView, Status};
use crate::i18n::{t_string, use_i18n};

/// In the contact card: the owner's availability for each kind of work, the
/// day it was last stated, and the promise that every proposal is read.
/// Nothing until the owner states one.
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
                let updated = latest_update(&stated);
                (!stated.is_empty()).then(|| view! {
                    <section class="availability" aria-labelledby="availability-title">
                        <p class="availability-head">
                            <b id="availability-title">{move || t_string!(i18n, availability.heading)}</b>
                            {updated.map(|day| view! {
                                <span>
                                    {move || {
                                        t_string!(i18n, availability.updated_on, date = &day.written(i18n.get_locale()))
                                            .to_string()
                                    }}
                                </span>
                            })}
                        </p>
                        <ul>
                            {stated
                                .into_iter()
                                .map(|availability| {
                                    let status = availability.status;
                                    view! {
                                        <li data-status=status.map(Status::code)>
                                            <i aria-hidden="true"></i>
                                            <b>{move || availability.kind.label(i18n.get_locale())}</b>
                                            <span>
                                                {move || status.map(|status| capitalized(status.label(i18n.get_locale())))}
                                            </span>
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
