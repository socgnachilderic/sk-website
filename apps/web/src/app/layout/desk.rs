use leptos::prelude::*;

use super::{LanguageMenu, PageMeta, ThemeToggle, WithOwner};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::components::Logo;

/// The frame of the private pages (signing in, the account, the
/// administration): a plain sheet with its title block, kept out of search
/// engines. While the site has no owner, they lead to the setup page.
#[component]
pub(crate) fn Desk(
    /// The document title, given the owner's name.
    title: fn(Locale, &str) -> String,
    /// The label of the title block.
    sheet: fn(Locale) -> &'static str,
    /// A wide sheet, for an editor, instead of a narrow column.
    #[prop(optional)]
    wide: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let i18n = use_i18n();
    let children = StoredValue::new(children);

    view! {
        <WithOwner set_up=true render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = {
                let name = name.clone();
                Signal::derive(move || title(i18n.get_locale(), &name))
            };
            let home_label = Signal::derive(move || {
                t_string!(i18n, header.home_link, name = &name).to_string()
            });
            view! {
                <DeskFrame title home_label sheet wide>
                    {children.with_value(|children| children())}
                </DeskFrame>
            }
        } />
    }
}

/// The desk itself, for a page that does without the owner: the setup page,
/// shown while there is none.
#[component]
pub(crate) fn DeskFrame(
    title: Signal<String>,
    /// What the logo, a link home, says to a screen reader.
    home_label: Signal<String>,
    sheet: fn(Locale) -> &'static str,
    #[prop(optional)] wide: bool,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <PageMeta title page=None />
        <header class="sheet-top desk-top layout-container">
            <a
                class="logo"
                href=move || Page::Home.path(i18n.get_locale())
                aria-label=home_label
            >
                <Logo />
            </a>
            <span>{move || sheet(i18n.get_locale())}</span>
            <div class="desk-tools">
                <LanguageMenu id="desk-language" />
                <ThemeToggle />
            </div>
        </header>
        <main class="desk layout-container" class:desk-wide=wide id="content" tabindex="-1">
            {children()}
        </main>
    }
}
