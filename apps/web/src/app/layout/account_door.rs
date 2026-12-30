use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::account::{DeskAccess, fetch_desk_access};
use crate::i18n::{t_string, use_i18n};

/// The way to one's own part of the site, on every public page: signing in,
/// then the account, or the workshop for the owner.
#[derive(Debug, Clone, Copy)]
pub(super) struct AccountDoor(RwSignal<DeskAccess>);

impl AccountDoor {
    /// The page is drawn as for a visitor, and learns who reads it once it is
    /// live: what the server sends stays the same for everyone. Until then the
    /// link works too, since the sign-in page leads whoever is signed in to
    /// where they belong.
    pub(super) fn new() -> Self {
        let i18n = use_i18n();
        let access = RwSignal::new(DeskAccess::Visitor);
        Effect::new(move |_| {
            let locale = i18n.get_locale_untracked();
            spawn_local(async move {
                if let Ok(found) = fetch_desk_access(locale, false).await {
                    // The page may be gone by then.
                    let _ = access.try_set(found);
                }
            });
        });
        Self(access)
    }
}

#[component]
pub(super) fn AccountLink(
    door: AccountDoor,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <a class=class href=move || door.0.get().page().path(i18n.get_locale())>
            {move || match door.0.get() {
                DeskAccess::Visitor => t_string!(i18n, header.sign_in),
                DeskAccess::Elsewhere => t_string!(i18n, header.account),
                DeskAccess::Owner => t_string!(i18n, header.workshop),
            }}
        </a>
    }
}
