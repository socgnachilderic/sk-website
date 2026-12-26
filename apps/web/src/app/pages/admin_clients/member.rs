use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::clients_page::Team;
use crate::features::clients::{MemberView, resend_member_invitation};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Toaster, Tooltip};
use crate::shared::hydration::use_hydrated;

/// Someone of an organisation: their name and address, their link sent
/// again, or their way out.
#[component]
pub(super) fn MemberRow(organisation: String, member: MemberView, team: Team) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let MemberView { name, email, .. } = member.clone();
    let held = StoredValue::new((organisation, member));
    let resend = move |_| {
        let (organisation, member) = held.get_value();
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();

            match resend_member_invitation(organisation, member.account).await {
                Ok(()) => toaster
                    .say(td_string!(locale, clients.resent, email = member.email).to_string()),
                Err(error) => toaster.fail(error.message(locale)),
            }
        });
    };
    let named = name.clone();
    let resend_label =
        Signal::derive(move || t_string!(i18n, clients.resend_named, name = &named).to_string());
    let named = name.clone();
    let remove_label =
        Signal::derive(move || t_string!(i18n, clients.remove_named, name = &named).to_string());
    view! {
        <li>
            <div>
                <span class="t-title">{name}</span>
                <span class="t-sub">{email}</span>
            </div>
            <Tooltip text=resend_label>
                <button
                    class="ghost"
                    type="button"
                    aria-label=resend_label
                    disabled=move || !hydrated.get()
                    on:click=resend
                >
                    <Icon icon=icondata_lu::LuSend />
                </button>
            </Tooltip>
            <Tooltip text=remove_label>
                <button
                    class="ghost danger"
                    type="button"
                    aria-haspopup="dialog"
                    aria-label=remove_label
                    disabled=move || !hydrated.get()
                    on:click=move |_| {
                        team.leaving.set(Some(held.get_value()));
                        team.asking.set(true);
                    }
                >
                    <Icon icon=icondata_lu::LuUserMinus />
                </button>
            </Tooltip>
        </li>
    }
}
