use leptos::prelude::*;

use super::{LanguageMenu, PageMeta, ThemeToggle, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::shared::components::Logo;
use crate::shared::i18n::{Messages, fill, use_lang, use_messages};

/// The frame of the private pages (signing in, the account, the
/// administration): a plain sheet with its title block, kept out of search
/// engines.
#[component]
pub(crate) fn Desk(
    /// The document title, `{name}` being the owner's.
    title: fn(&Messages) -> &'static str,
    /// The label of the title block.
    sheet: fn(&Messages) -> &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let children = StoredValue::new(children);

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = {
                let name = name.clone();
                Signal::derive(move || fill(title(t.get()), "name", &name))
            };
            view! {
                <PageMeta title page=None />
                <header class="sheet-top desk-top layout-container">
                    <a
                        class="logo"
                        href=move || Page::Home.path(lang.get())
                        aria-label=move || fill(t.get().header.home_link, "name", &name)
                    >
                        <Logo />
                    </a>
                    <span>{move || sheet(t.get())}</span>
                    <div class="desk-tools">
                        <LanguageMenu id="desk-language" />
                        <ThemeToggle />
                    </div>
                </header>
                <main class="desk layout-container" id="content" tabindex="-1">
                    {children.with_value(|children| children())}
                </main>
            }
        } />
    }
}
