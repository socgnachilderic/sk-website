use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub(crate) fn NotFoundPage() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <main class="layout-container py-20 space-y-4">
            <h1 class="text-4xl font-semibold">"Page not found"</h1>
            <A href="/" attr:class="text-red-500 underline">"Back to home"</A>
        </main>
    }
}
