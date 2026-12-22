use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;
use leptos_use::on_click_outside;

use super::section::{Group, Section};
use crate::app::routes::Page;
use crate::features::account::sign_out;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;

/// The owner at the foot of the sidebar: their initials, name and role,
/// opening a menu toward the settings (availability, account and security),
/// the site, and signing out. On a settings page, the card carries the
/// vermilion bead the sidebar gives the current section.
#[component]
pub(crate) fn AccountCard(owner: OwnerIdentity, current: Section) -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    let container = NodeRef::<Div>::new();
    let button = NodeRef::<leptos::html::Button>::new();
    let initials: String = [&owner.first_name, &owner.last_name]
        .iter()
        .filter_map(|name| name.chars().next())
        .flat_map(char::to_uppercase)
        .collect();
    let name = format!("{} {}", owner.first_name, owner.last_name.to_uppercase());

    let _ = on_click_outside(container, move |_| open.set(false));
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && open.get_untracked() {
            open.set(false);
            if let Some(button) = button.get_untracked() {
                _ = button.focus();
            }
        }
    });
    on_cleanup(move || escape.remove());
    let leave = move |_| {
        spawn_local(async move {
            _ = sign_out().await;
            browser::go_to(&Page::SignIn.path(i18n.get_locale_untracked()));
        });
    };

    view! {
        <div
            class="me"
            class:here=current.group() == Some(Group::Settings)
            data-open=move || open.get().to_string()
            node_ref=container
        >
            <button
                class="me-btn"
                type="button"
                aria-expanded=move || open.get().to_string()
                aria-controls="me-menu"
                aria-label=move || t_string!(i18n, admin.account_menu)
                data-tip=name.clone()
                node_ref=button
                on:click=move |_| open.update(|open| *open = !*open)
            >
                <span class="bead" aria-hidden="true"></span>
                <span class="avatar" aria-hidden="true">{initials}</span>
                <span class="me-text">
                    <b>{name.clone()}</b>
                    <small>{move || t_string!(i18n, admin.role_owner)}</small>
                </span>
                <span class="me-chev" aria-hidden="true">
                    <Icon icon=icondata_lu::LuChevronsUpDown />
                </span>
            </button>
            <div class="me-menu" id="me-menu">
                <p class="me-label">{move || Group::Settings.label(i18n.get_locale())}</p>
                {Group::Settings
                    .sections()
                    .filter_map(|section| section.page().map(|page| (section, page)))
                    .map(|(section, page)| {
                        view! {
                            <a
                                href=move || page.path(i18n.get_locale())
                                aria-current=(section == current).then_some("page")
                                on:click=move |_| open.set(false)
                            >
                                <Icon icon=section.icon() />
                                {move || section.label(i18n.get_locale())}
                            </a>
                        }
                    })
                    .collect_view()}
                <hr />
                <a href=move || Page::Home.path(i18n.get_locale())>
                    <Icon icon=icondata_lu::LuArrowUpRight />
                    {move || t_string!(i18n, admin.to_site)}
                </a>
                <hr />
                <button type="button" class="danger" on:click=leave>
                    <Icon icon=icondata_lu::LuLogOut />
                    {move || t_string!(i18n, admin.sign_out)}
                </button>
            </div>
        </div>
    }
}
