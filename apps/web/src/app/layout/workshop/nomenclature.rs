use leptos::prelude::*;
use leptos_icons::Icon;

use super::account_card::AccountCard;
use super::fold::Fold;
use super::section::{Group, Section};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Logo;

/// The sidebar, drawn like a drawing's nomenclature: chalk on an ink
/// cartouche, the sections grouped under mono headings, the current one
/// marked by the vermilion bead. The owner's account closes it, and opens
/// the settings.
#[component]
pub(crate) fn Nomenclature(current: Section, owner: OwnerIdentity) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <aside class="side" id="workshop-nav" aria-label=move || t_string!(i18n, admin.nav_label)>
            <div class="side-head">
                <a class="side-logo" href=move || Page::Admin.path(i18n.get_locale())>
                    <Logo />
                    <span class="wordmark">
                        <b>{move || t_string!(i18n, admin.workshop)}</b>
                        <small>{move || t_string!(i18n, admin.subtitle)}</small>
                    </span>
                </a>
                <Fold />
            </div>
            <nav class="side-nav">
                <ul class="side-list">
                    <NavItem section=Section::Dashboard current />
                </ul>
                {Group::SIDEBAR
                    .into_iter()
                    .map(|group| {
                        view! {
                            <div class="side-group">
                                <p class="side-label">{move || group.label(i18n.get_locale())}</p>
                                <ul class="side-list">
                                    {group
                                        .sections()
                                        .map(|section| view! { <NavItem section current /> })
                                        .collect_view()}
                                </ul>
                            </div>
                        }
                    })
                    .collect_view()}
            </nav>
            <AccountCard owner current />
        </aside>
    }
}

/// One section: a link, or a mark of what is coming.
#[component]
fn NavItem(section: Section, current: Section) -> impl IntoView {
    let i18n = use_i18n();
    let label = move || section.label(i18n.get_locale());
    let inner = move || {
        view! {
            <span class="bead" aria-hidden="true"></span>
            <span class="nav-icon" aria-hidden="true">
                <Icon icon=section.icon() />
            </span>
            <span class="nav-label">{label}</span>
        }
    };

    view! {
        <li>
            {match section.page() {
                Some(page) => {
                    view! {
                        <a
                            class="nav-item"
                            href=move || page.path(i18n.get_locale())
                            aria-current=(section == current).then_some("page")
                            data-tip=label
                        >
                            {inner()}
                        </a>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <span class="nav-item soon" aria-disabled="true" data-tip=label>
                            {inner()}
                            <small class="nav-soon">{move || t_string!(i18n, admin.soon)}</small>
                        </span>
                    }
                        .into_any()
                }
            }}
        </li>
    }
}
