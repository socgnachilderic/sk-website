use leptos::prelude::*;
use leptos_router::components::Redirect;

use crate::app::pages::UnavailablePage;
use crate::app::routes::Page;
use crate::features::profile::{OwnerIdentity, use_owner};
use crate::features::site_pages::SiteCopy;
use crate::i18n::use_i18n;

/// Renders a page once the owner's identity and their words are known, or the "unavailable"
/// page when it cannot be read. While the site has no owner yet, a public
/// page is unavailable too, and a private one (`set_up`) leads to the setup
/// page: the administration is where the owner is created.
///
/// A transition rather than a suspense, so that a resource of the page
/// reloading later never takes the page down and up again.
#[component]
pub(crate) fn WithOwner<F, V>(render: F, #[prop(optional)] set_up: bool) -> impl IntoView
where
    F: Fn(OwnerIdentity) -> V + Clone + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let owner = use_owner();
    let copy = SiteCopy::use_copy();
    let i18n = use_i18n();

    view! {
        <Transition>
            {move || {
                let render = render.clone();
                Suspend::new(async move {
                    copy.ready().await;

                    match owner.await {
                        Ok(Some(owner)) => render(owner).into_any(),
                        Ok(None) if set_up => {
                            let setup = Page::SetUp.path(i18n.get_locale_untracked());
                            view! { <Redirect path=setup /> }.into_any()
                        }
                        Ok(None) => {
                            #[cfg(feature = "ssr")]
                            tracing::warn!("the site has no owner yet: set it up from the sign-in page");
                            view! { <UnavailablePage /> }.into_any()
                        }
                        Err(_) => view! { <UnavailablePage /> }.into_any(),
                    }
                })
            }}
        </Transition>
    }
}
