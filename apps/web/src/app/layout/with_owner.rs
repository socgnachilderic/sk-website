use leptos::prelude::*;

use crate::app::pages::UnavailablePage;
use crate::features::profile::{OwnerIdentity, use_owner};

/// Renders a page once the owner's identity is known, or the "unavailable"
/// page when it cannot be read.
#[component]
pub(crate) fn WithOwner<F, V>(render: F) -> impl IntoView
where
    F: Fn(OwnerIdentity) -> V + Clone + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let owner = use_owner();

    view! {
        <Suspense>
            {move || {
                let render = render.clone();
                Suspend::new(async move {
                    match owner.await {
                        Ok(Some(owner)) => render(owner).into_any(),
                        Ok(None) => {
                            #[cfg(feature = "ssr")]
                            tracing::error!("the owner is not registered: run `sk-cli seed`");
                            view! { <UnavailablePage /> }.into_any()
                        }
                        Err(_) => view! { <UnavailablePage /> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
