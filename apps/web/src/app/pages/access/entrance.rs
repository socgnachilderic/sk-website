use leptos::prelude::*;
use leptos_router::components::Redirect;

use crate::app::routes::Page;
use crate::i18n::use_i18n;

/// `/admin`: the account, which leads a visitor to signing in, and to the
/// setup while the site has no owner.
#[component]
pub(crate) fn AdminEntrance() -> impl IntoView {
    let i18n = use_i18n();
    view! { <Redirect path=Page::Account.path(i18n.get_locale_untracked()) /> }
}
