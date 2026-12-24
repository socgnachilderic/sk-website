use leptos::prelude::*;
use leptos_icons::Icon;

use super::section::Section;
use crate::app::layout::{LanguageMenu, ThemeToggle};
use crate::app::routes::Page;
use crate::i18n::{t_string, use_i18n};

/// The top bar, a drawing's title block: cells separated by rules, the trail
/// to the page on the left, the way back to the site, the language and the
/// theme on the right, and a graduated ruler along its lower edge.
#[component]
pub(crate) fn Cartouche(
    current: Section,
    /// The thing the page is about, after its section: a presentation's title.
    leaf: Option<Signal<String>>,
    /// The sidebar opened as a drawer, on a phone.
    drawer: RwSignal<bool>,
    /// The command palette.
    palette: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let section_crumb = move || {
        let label = current.label(i18n.get_locale());

        match (leaf, current.page()) {
            (Some(_), Some(page)) => {
                view! { <a href=move || page.path(i18n.get_locale())>{label}</a> }.into_any()
            }
            _ => view! { <span>{label}</span> }.into_any(),
        }
    };

    view! {
        <header class="cartouche">
            <div class="cell where">
                <button
                    class="icon-btn drawer-btn"
                    type="button"
                    aria-controls="workshop-nav"
                    aria-expanded=move || drawer.get().to_string()
                    aria-label=move || t_string!(i18n, admin.open_nav)
                    on:click=move |_| drawer.set(true)
                >
                    <Icon icon=icondata_lu::LuMenu />
                </button>
                <nav aria-label=move || t_string!(i18n, admin.breadcrumb)>
                    <ol class="crumbs">
                        {(current != Section::Dashboard)
                            .then(|| {
                                view! {
                                    <li>
                                        <a href=move || Page::Admin.path(i18n.get_locale())>
                                            {move || t_string!(i18n, admin.workshop)}
                                        </a>
                                    </li>
                                }
                            })}
                        // The group is no page: a trail that names a leaf leaves it out.
                        {current
                            .group()
                            .filter(|_| leaf.is_none())
                            .map(|group| view! { <li><span>{move || group.label(i18n.get_locale())}</span></li> })}
                        <li aria-current=leaf.is_none().then_some("page")>{section_crumb}</li>
                        {leaf.map(|leaf| view! { <li aria-current="page"><span>{leaf}</span></li> })}
                    </ol>
                </nav>
            </div>
            <div class="cell cell-palette">
                <button
                    class="palette-open"
                    type="button"
                    aria-haspopup="dialog"
                    aria-expanded=move || palette.get().to_string()
                    on:click=move |_| palette.set(true)
                >
                    <Icon icon=icondata_lu::LuSearch />
                    <span>{move || t_string!(i18n, admin.palette.open)}</span>
                    <kbd aria-hidden="true">"Ctrl K"</kbd>
                </button>
            </div>
            <div class="cell">
                <a class="to-site pencil" href=move || Page::Home.path(i18n.get_locale())>
                    {move || t_string!(i18n, admin.to_site)}
                    <Icon icon=icondata_lu::LuArrowUpRight />
                </a>
            </div>
            <div class="cell cell-tools">
                <LanguageMenu id="workshop-language" />
                <ThemeToggle />
            </div>
            <div class="ruler" aria-hidden="true">
                <i></i>
            </div>
        </header>
    }
}
