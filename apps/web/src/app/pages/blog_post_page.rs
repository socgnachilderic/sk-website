use leptos::Params;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;

#[derive(Debug, Clone, PartialEq, Eq, Params)]
struct BlogPostParams {
    id: Option<u32>,
}

#[component]
pub(crate) fn BlogPostPage() -> impl IntoView {
    let params = use_params::<BlogPostParams>();
    let id = move || params.read().as_ref().ok().and_then(|params| params.id);

    view! {
        <main class="layout-container py-20 space-y-4">
            <A href="/" attr:class="text-red-500 underline">"Back to home"</A>
            <p>
                {move || match id() {
                    Some(id) => format!("Blog post {id}"),
                    None => "Unknown blog post".to_owned(),
                }}
            </p>
        </main>
    }
}
