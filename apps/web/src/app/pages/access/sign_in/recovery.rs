//! A printed recovery code, for a lost device.

use icondata_lu::LuLifeBuoy;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::state::{SignIn, flatten, value};
use crate::features::account::sign_in_with_recovery_code;
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// A printed recovery code, for the owner who lost their devices.
#[component]
pub(super) fn RecoveryCodeForm(sign_in: SignIn) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let recovery = NodeRef::<Input>::new();
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = value(recovery);
        sign_in.start();
        spawn_local(async move {
            sign_in.finish(
                flatten(sign_in_with_recovery_code(typed).await),
                i18n.get_locale_untracked(),
            );
        });
    };

    view! {
        <details class="recovery">
            <summary>
                <span class="method-icon" aria-hidden="true">
                    <Icon icon=LuLifeBuoy />
                </span>
                {move || t_string!(i18n, sign_in.recovery_summary)}
            </summary>
            <form on:submit=submit>
                <label for="recovery-code">{move || t_string!(i18n, sign_in.recovery_label)}</label>
                <input
                    id="recovery-code"
                    name="recovery-code"
                    node_ref=recovery
                    required
                    autocomplete="off"
                    autocapitalize="characters"
                    spellcheck="false"
                    placeholder="XXXX-XXXX-XXXX"
                />
                <button
                    class="btn btn-ghost"
                    type="submit"
                    disabled=move || sign_in.pending.get() || !hydrated.get()
                >
                    {move || t_string!(i18n, sign_in.recovery_button)}
                </button>
            </form>
        </details>
    }
}
