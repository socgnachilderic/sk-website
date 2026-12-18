use leptos::prelude::*;

use super::model::headline;
use super::{AvailabilityResource, Status};
use crate::app::routes::HomeSection;
use crate::i18n::use_i18n;

/// On the first screen: the availability in one line, leading to the
/// contact card that details it. Nothing until the owner states one.
#[component]
pub(crate) fn AvailabilityHeadline() -> impl IntoView {
    let i18n = use_i18n();
    let resource = expect_context::<AvailabilityResource>();
    let contact = format!("#{}", HomeSection::Contact.anchor());

    view! {
        <Suspense>
            {move || {
                let contact = contact.clone();
                Suspend::new(async move {
                    let availabilities = resource.await.unwrap_or_default();
                    let line = move || headline(i18n.get_locale(), &availabilities);
                    line().map(|(status, _)| {
                        view! {
                            <a class="availability-line" href=contact data-status=Status::code(status)>
                                <i aria-hidden="true"></i>
                                <span>{move || line().map(|(_, text)| text)}</span>
                            </a>
                        }
                    })
                })
            }}
        </Suspense>
    }
}
