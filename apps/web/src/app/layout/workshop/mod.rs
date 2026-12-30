//! The workshop: the frame of the owner's administration under
//! `/{lang}/admin/…`. An ink sidebar, the nomenclature of every section; a
//! title block across the top; the page in between. Signing in and the setup
//! keep their sheet ([`super::Desk`]); recruiters never see this frame.

mod account_card;
mod cartouche;
mod fold;
mod nomenclature;
mod palette;
mod section;

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use super::{Desk, PageMeta, WithOwner};
use crate::app::pages::NotFoundPage;
use crate::features::account::{DeskAccess, fetch_desk_access};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::components::{ToastShelf, Toaster, close_on_escape};
use cartouche::Cartouche;
use nomenclature::Nomenclature;
use palette::Palette;
pub(crate) use section::Section;

/// A page of the administration, framed by the workshop once the visitor is
/// known to be the owner. Anyone else is told what an unknown address tells:
/// nothing says there is a workshop here (`server/workshop_wall.rs` answers
/// `404` with it). A page shared with them (the account) gives `sheet` to
/// keep them on its plain sheet instead. While the site has no owner, it
/// leads to the setup.
#[component]
pub(crate) fn Workshop(
    /// The section the page belongs to, marked in the sidebar.
    section: Section,
    /// The document title, given the owner's name.
    title: fn(Locale, &str) -> String,
    /// What the page is about, closing the trail: a presentation's title.
    #[prop(optional, into)]
    leaf: Option<Signal<String>>,
    /// A wide page, for an editor, instead of a column.
    #[prop(optional)]
    wide: bool,
    /// The sheet's label, for a page others may read too.
    #[prop(optional)]
    sheet: Option<fn(Locale) -> &'static str>,
    children: ChildrenFn,
) -> impl IntoView {
    let i18n = use_i18n();
    let access = Resource::new(|| (), |()| fetch_desk_access());
    let children = StoredValue::new(children);

    view! {
        <WithOwner set_up=true render=move |owner: OwnerIdentity| {
            view! {
                <Transition>
                    {move || {
                        let owner = owner.clone();
                        Suspend::new(async move {
                            match access.await {
                                Ok(DeskAccess::Owner) => {
                                    view! {
                                        <Bench owner section title leaf wide>
                                            {children.with_value(|children| children())}
                                        </Bench>
                                    }
                                        .into_any()
                                }
                                Ok(_) if let Some(sheet) = sheet => {
                                    view! {
                                        <Desk title sheet wide>
                                            {children.with_value(|children| children())}
                                        </Desk>
                                    }
                                        .into_any()
                                }
                                Ok(_) => view! { <NotFoundPage /> }.into_any(),
                                Err(_) => {
                                    view! {
                                        <p class="failure" role="alert">
                                            {move || t_string!(i18n, sign_in.errors.unexpected)}
                                        </p>
                                    }
                                        .into_any()
                                }
                            }
                        })
                    }}
                </Transition>
            }
        } />
    }
}

/// The frame itself.
#[component]
fn Bench(
    owner: OwnerIdentity,
    section: Section,
    title: fn(Locale, &str) -> String,
    leaf: Option<Signal<String>>,
    wide: bool,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let name = owner.full_name();
    let title = Signal::derive(move || title(i18n.get_locale(), &name));
    let drawer = RwSignal::new(false);
    let palette = RwSignal::new(false);
    // A page reached from the drawer closes it, and so does Escape.
    let location = use_location();
    Effect::new(move |_| {
        location.pathname.track();
        drawer.set(false);
    });
    close_on_escape(drawer, || ());
    provide_context(owner.clone());
    Toaster::provide();

    view! {
        <PageMeta title page=None />
        <div class="workshop" class:nav-open=move || drawer.get()>
            <Nomenclature current=section owner />
            <div class="work">
                <Cartouche current=section leaf drawer palette />
                <main class="workshop-main" id="content" tabindex="-1">
                    <div class="desk" class:desk-wide=wide>
                        {children()}
                    </div>
                </main>
            </div>
            <div class="scrim" aria-hidden="true" on:click=move |_| drawer.set(false)></div>
            <Palette open=palette />
            <ToastShelf
                undo_label=Signal::derive(move || t_string!(i18n, admin.undo).to_owned())
                close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
            />
        </div>
    }
}
