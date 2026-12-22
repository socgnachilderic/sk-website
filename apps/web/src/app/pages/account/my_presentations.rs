use leptos::prelude::*;

use crate::app::routes::Detail;
use crate::features::invitations::MyInvitationView;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::Card;

/// What a recruiter was invited to read, on their account page.
#[component]
pub(super) fn MyPresentations(invitations: Vec<MyInvitationView>) -> impl IntoView {
    let i18n = use_i18n();

    (!invitations.is_empty()).then(|| view! {
        <Card heading=|locale| td_string!(locale, account.my_presentations)>
            <p class="hint">{move || t_string!(i18n, account.my_presentations_body)}</p>
            <ul class="my-presentations">
                {invitations.into_iter().map(|invitation| view! { <MyPresentation invitation /> }).collect_view()}
            </ul>
        </Card>
    })
}

#[component]
fn MyPresentation(invitation: MyInvitationView) -> impl IntoView {
    let i18n = use_i18n();
    let MyInvitationView {
        sent,
        label,
        expires,
        live,
    } = invitation;
    let when = move || {
        if live {
            t_string!(
                i18n,
                account.until,
                date = &expires.written(i18n.get_locale())
            )
            .to_string()
        } else {
            t_string!(i18n, account.ended).to_owned()
        }
    };
    view! {
        <li class:ended=!live>
            {if live {
                view! { <a href=move || Detail::Presentation.path(i18n.get_locale(), &sent)>{label}</a> }.into_any()
            } else {
                view! { <span>{label}</span> }.into_any()
            }}
            <span class="hint">{when}</span>
        </li>
    }
}
