use leptos::prelude::*;

use crate::features::account::SocialAccount;
use crate::i18n::{t_string, use_i18n};

/// The accounts people already have elsewhere, as ways in; nothing when
/// none is offered.
#[component]
pub(crate) fn Elsewhere(accounts: Vec<SocialAccount>) -> impl IntoView {
    let i18n = use_i18n();

    (!accounts.is_empty()).then(|| {
        view! {
            <div class="elsewhere">
                {accounts
                    .into_iter()
                    .map(|account| {
                        let label = account.label.clone();
                        view! {
                            // Out of the router's hands: the server answers.
                            <a class="btn btn-line" href=account.path() rel="external">
                                {move || t_string!(i18n, join.with, account = &label).to_string()}
                            </a>
                        }
                    })
                    .collect_view()}
            </div>
        }
    })
}
