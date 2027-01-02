use leptos::prelude::*;

use leptos_router::hooks::use_location;

use crate::app::routes::{HomeSection, Page};
use crate::features::profile::OwnerIdentity;
use crate::features::site_pages::{SiteCopy, WrittenPage};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Logo;

use super::footer_quote::FooterQuote;
use super::header::use_section_link;
use super::links::{GITHUB_PROFILE, LINKEDIN_PROFILE, SOURCE_REPOSITORY};

/// The foot of every page: a passage of the reading notebook, who the owner
/// is and the workshop line, the pages to explore and where to follow
/// them, then the copyright and the legal pages.
#[component]
pub(crate) fn SiteFooter(owner: OwnerIdentity) -> impl IntoView {
    let i18n = use_i18n();
    let name = owner.full_name();
    let location = use_location();
    let page = move |page: Page| move || page.path(i18n.get_locale());
    let current = move |page: Page| {
        move || (location.pathname.get() == page.path(i18n.get_locale())).then_some("page")
    };

    view! {
        <footer class="site-footer">
            <div class="layout-container">
                <FooterQuote />
                <div class="foot">
                    <div class="foot-intro">
                        <a class="logo" href="#top" aria-label=move || t_string!(i18n, footer.back_to_top)>
                            <Logo />
                        </a>
                        <p>{move || t_string!(i18n, footer.summary)}</p>
                        <p class="colophon">
                            {move || t_string!(i18n, footer.colophon)}
                            " "
                            <a class="pencil" href=SOURCE_REPOSITORY>
                                {move || t_string!(i18n, footer.source_link)}
                            </a>
                            "."
                        </p>
                    </div>
                    <Explore />
                    <nav aria-labelledby="footer-follow">
                        <h2 id="footer-follow">{move || t_string!(i18n, footer.follow)}</h2>
                        <ul>
                            <li>
                                <a href=GITHUB_PROFILE rel="me">
                                    "GitHub"
                                </a>
                            </li>
                            <li>
                                <a href=LINKEDIN_PROFILE rel="me">
                                    "LinkedIn"
                                </a>
                            </li>
                            <li>
                                <a href=page(Page::Contact)>{move || t_string!(i18n, footer.contact)}</a>
                            </li>
                            <li>
                                <a href=page(Page::ClientSpace)>{move || t_string!(i18n, footer.client_space)}</a>
                            </li>
                        </ul>
                    </nav>
                </div>
                <div class="base">
                    <span>{move || t_string!(i18n, footer.copyright, name = &name).to_string()}</span>
                    <nav aria-label=move || t_string!(i18n, footer.legal)>
                        <a href=page(Page::Legal) aria-current=current(Page::Legal)>
                            {move || t_string!(i18n, footer.legal)}
                        </a>
                        <a href=page(Page::Privacy) aria-current=current(Page::Privacy)>
                            {move || t_string!(i18n, footer.privacy)}
                        </a>
                    </nav>
                </div>
            </div>
        </footer>
    }
}

/// The public pages, the home page's path included: the bar keeps only the
/// main ones.
#[component]
fn Explore() -> impl IntoView {
    let i18n = use_i18n();
    let section = use_section_link();
    let copy = SiteCopy::use_copy();
    let page = move |page: Page| move || page.path(i18n.get_locale());
    view! {
        <nav aria-labelledby="footer-explore">
            <h2 id="footer-explore">{move || t_string!(i18n, footer.explore)}</h2>
            <ul>
                <li>
                    <a href=page(Page::Projects)>{move || t_string!(i18n, header.work)}</a>
                </li>
                <li>
                    <a href=page(Page::Articles)>{move || t_string!(i18n, header.articles)}</a>
                </li>
                <li>
                    <a href=page(Page::Workshops)>{move || t_string!(i18n, header.workshops)}</a>
                </li>
                <li>
                    <a href=move || section(HomeSection::Path)>{move || t_string!(i18n, header.path)}</a>
                </li>
                <li>
                    <a href=page(Page::Method)>{move || t_string!(i18n, header.method)}</a>
                </li>
                <li>
                    <a href=page(Page::Resume)>{move || t_string!(i18n, header.resume)}</a>
                </li>
                <li>
                    <a href=page(Page::Reading)>{move || t_string!(i18n, footer.reading)}</a>
                </li>
                // Once a client's words are published.
                <Show when=move || copy.has_testimonials()>
                    <li>
                        <a href=page(Page::Testimonials)>{move || t_string!(i18n, footer.testimonials)}</a>
                    </li>
                </Show>
                // The pages the owner writes, once published.
                {WrittenPage::ALL
                    .map(|written| {
                        view! {
                            <Show when=move || copy.is_published(written)>
                                <li>
                                    <a href=page(written.page())>{move || written.label(i18n.get_locale())}</a>
                                </li>
                            </Show>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}
