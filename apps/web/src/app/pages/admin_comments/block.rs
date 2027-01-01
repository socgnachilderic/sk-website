use leptos::prelude::*;

use super::judging::{Judging, signature};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Checkbox, Dialog};

/// Blocks a comment's author, hiding all they wrote if asked.
#[component]
pub(super) fn BlockDialog(judging: Judging) -> impl IntoView {
    let i18n = use_i18n();
    let hide_all = RwSignal::new(false);
    Effect::new(move |_| {
        if judging.blocking.get() {
            hide_all.set(false);
        }
    });
    let title = Signal::derive(move || {
        let locale = i18n.get_locale();
        let name = judging
            .line
            .with(|line| line.as_ref().map(|line| signature(line, locale)))
            .unwrap_or_default();
        t_string!(i18n, moderation.block_title, name = name).to_string()
    });

    view! {
        <Dialog
            open=judging.blocking
            id="block-member"
            title
            lead=Signal::derive(move || t_string!(i18n, moderation.block_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form
                class="modal-form"
                on:submit=move |event| {
                    event.prevent_default();
                    judging.blocking.set(false);
                    judging.block(hide_all.get_untracked(), i18n.get_locale_untracked());
                }
            >
                <label class="choice-line">
                    <Checkbox
                        checked=move || hide_all.get()
                        mixed=|| false
                        label=move || t_string!(i18n, moderation.hide_all).to_owned()
                        changed=move |wants| hide_all.set(wants)
                    />
                    <span>{move || t_string!(i18n, moderation.hide_all)}</span>
                </label>
                <footer class="modal-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| judging.blocking.set(false)>
                        {move || t_string!(i18n, admin.cancel)}
                    </button>
                    <button class="btn danger" type="submit">
                        {move || t_string!(i18n, moderation.block)}
                    </button>
                </footer>
            </form>
        </Dialog>
    }
}
