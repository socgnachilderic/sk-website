use leptos::prelude::*;

const CLASS: &str = "bg-red-500 hover:bg-red-700 inline-flex items-center justify-center \
                     whitespace-nowrap text-lg font-medium transition-colors \
                     focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-red-300 \
                     focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 \
                     rounded-full text-white h-10 px-4 py-2";

/// Primary call-to-action button. Extra attributes are forwarded with
/// `attr:` (e.g. `<Button attr:disabled=true>`).
#[component]
pub(crate) fn Button(children: Children) -> impl IntoView {
    view! {
        <button type="button" class=CLASS>
            {children()}
        </button>
    }
}
