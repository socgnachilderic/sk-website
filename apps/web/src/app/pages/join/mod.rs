//! `/{lang}/join`: a visitor becomes a member, with an address or with an
//! account they already have elsewhere, then tells their name.

mod ask;
mod elsewhere;
mod name;

use leptos::prelude::*;
use leptos_router::components::Redirect;
use leptos_router::hooks::use_query_map;

use self::ask::{AskForLink, Setback};
pub(in crate::app::pages) use self::elsewhere::Elsewhere;
use self::name::NameForm;
use crate::app::layout::Desk;
use crate::app::routes::Page;
use crate::features::account::{JoiningView, fetch_joining};
use crate::i18n::{td_string, use_i18n};

#[component]
pub(crate) fn JoinPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = use_query_map();
    let joining = Resource::new(|| (), |()| fetch_joining());

    view! {
        <Desk
            title=|locale, name| td_string!(locale, join.title, name = name).to_string()
            sheet=|locale| td_string!(locale, join.sheet)
        >
            <Transition>
                {move || Suspend::new(async move {
                    match joining.await {
                        Ok(JoiningView::SignedIn) => {
                            let account = Page::Account.path(i18n.get_locale_untracked());
                            view! { <Redirect path=account /> }.into_any()
                        }
                        Ok(JoiningView::AlmostThere { email, first_name, last_name }) => {
                            view! { <NameForm email first_name last_name /> }.into_any()
                        }
                        Ok(JoiningView::Visitor(accounts)) => {
                            let setback = query
                                .with_untracked(|query| query.get("entry"))
                                .and_then(|entry| Setback::parse(&entry));
                            view! { <AskForLink accounts setback /> }.into_any()
                        }
                        Err(error) => {
                            view! {
                                <p class="failure" role="alert">{move || error.message(i18n.get_locale())}</p>
                            }
                                .into_any()
                        }
                    }
                })}
            </Transition>
        </Desk>
    }
}
