use leptos::prelude::*;

use crate::features::profile::{About, Hero, fetch_owner_profile};
use crate::features::resume::{Resume, Services, Stats};
use crate::shared::components::organisms::Navbar;

#[component]
pub(crate) fn HomePage() -> impl IntoView {
    let owner = OnceResource::new(fetch_owner_profile());

    view! {
        <Suspense fallback=|| view! { <p class="layout-container py-20">"Loading…"</p> }>
            {move || Suspend::new(async move {
                match owner.await {
                    Ok(Some(profile)) => {
                        view! {
                            <Hero profile=profile.clone() />
                            <Navbar />
                            <main>
                                <About profile />
                                <Resume />
                                <Stats />
                                <Services />
                            </main>
                        }
                            .into_any()
                    }
                    Ok(None) => {
                        view! {
                            <p class="layout-container py-20">
                                "The website owner has not been registered yet: run "
                                <code>"sk-cli seed"</code>"."
                            </p>
                        }
                            .into_any()
                    }
                    Err(_) => {
                        view! {
                            <p class="layout-container py-20">
                                "The page could not be loaded. Please try again later."
                            </p>
                        }
                            .into_any()
                    }
                }
            })}
        </Suspense>
    }
}
