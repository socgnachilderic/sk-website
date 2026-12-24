use leptos::prelude::*;
use leptos_icons::Icon;

use super::tone::Tone;

/// A message inside a form or a page, with its icon: a failure is read out
/// at once, information when the reader gets to it. The region stays in
/// the page while empty, so a message that appears in it is announced.
#[component]
pub(crate) fn Alert(
    /// The message, or nothing to show.
    #[prop(into)]
    message: Signal<Option<String>>,
    #[prop(default = Tone::Error)] tone: Tone,
) -> impl IntoView {
    let role = if tone == Tone::Error {
        "alert"
    } else {
        "status"
    };

    view! {
        <div class="alert" data-tone=tone.code() role=role>
            {move || {
                message
                    .get()
                    .map(|message| {
                        view! {
                            <span aria-hidden="true"><Icon icon=tone.icon() /></span>
                            <p>{message}</p>
                        }
                    })
            }}
        </div>
    }
}
