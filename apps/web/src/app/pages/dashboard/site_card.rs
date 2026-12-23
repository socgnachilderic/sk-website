use leptos::prelude::*;
use leptos_icons::Icon;

use crate::app::routes::Page;
use crate::features::dashboard::SiteView;
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// What the public site shows now, each fact leading to where it is made.
#[component]
pub(super) fn SiteCard(site: SiteView) -> impl IntoView {
    let i18n = use_i18n();

    let availability = if site.availability_stated {
        view! {
            <dd class="quiet">
                <span class="ring on"></span>
                {move || t_string!(i18n, admin.dashboard.site.stated)}
            </dd>
        }
        .into_any()
    } else {
        view! {
            <dd class="quiet">
                <span class="ring"></span>
                {move || t_string!(i18n, admin.dashboard.site.unstated)}
                <small>{move || t_string!(i18n, admin.dashboard.site.hidden)}</small>
            </dd>
        }
        .into_any()
    };

    view! {
        <section class="card site-card" aria-labelledby="site-title">
            <header class="card-head">
                <h2 id="site-title">{move || t_string!(i18n, admin.dashboard.site.title)}</h2>
                <a class="more-link pencil" href=move || Page::Home.path(i18n.get_locale())>
                    {move || t_string!(i18n, admin.dashboard.site.to_site)}
                    <Icon icon=icondata_lu::LuArrowUpRight />
                </a>
            </header>
            <dl class="facts">
                <Fact page=Page::AdminAvailability label=|locale| td_string!(locale, admin.dashboard.site.availability)>
                    {availability}
                </Fact>
                <Fact page=Page::Projects label=|locale| td_string!(locale, admin.dashboard.site.case_studies)>
                    <dd>{site.case_studies}<small>{move || t_string!(i18n, admin.dashboard.site.published)}</small></dd>
                </Fact>
                <Fact page=Page::Resume label=|locale| td_string!(locale, admin.dashboard.site.catalogue)>
                    <dd>{site.catalogue}<small>{move || t_string!(i18n, admin.dashboard.site.items)}</small></dd>
                </Fact>
                <Fact page=Page::Reading label=|locale| td_string!(locale, admin.dashboard.site.reading)>
                    <dd>{site.books}<small>{move || t_string!(i18n, admin.dashboard.site.books)}</small></dd>
                </Fact>
            </dl>
        </section>
    }
}

/// A fact whose term links to where it is made; the link covers the whole
/// cell.
#[component]
fn Fact(page: Page, label: fn(Locale) -> &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div>
            <dt>
                <a href=move || page.path(i18n.get_locale())>{move || label(i18n.get_locale())}</a>
            </dt>
            {children()}
        </div>
    }
}
