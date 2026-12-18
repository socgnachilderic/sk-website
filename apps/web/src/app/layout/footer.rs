use leptos::prelude::*;

use crate::app::routes::{HomeSection, Page};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::Logo;

use super::footer_quote::FooterQuote;
use super::header::use_section_link;
use super::links::{GITHUB_PROFILE, LINKEDIN_PROFILE, PUBLIC_EMAIL, SOURCE_REPOSITORY, mail_to};
/// The work the 3D character's head comes from, and its licence (CC BY 4.0
/// asks for this credit).
const HEAD_SOURCE: &str =
    "https://sketchfab.com/3d-models/base-mesh-01-7fd03337ae85486192094b506722375c";
const HEAD_LICENCE: &str = "https://creativecommons.org/licenses/by/4.0/";

/// The foot of every page: a passage of the reading notebook, who the owner
/// is, the pages to explore, where to follow them, and the workshop line that links to the source
/// code and credits the 3D character's head.
#[component]
pub(crate) fn SiteFooter(owner: OwnerIdentity) -> impl IntoView {
    let i18n = use_i18n();
    let name = owner.full_name();

    view! {
        <footer class="site-footer">
            <div class="layout-container">
                <FooterQuote />
                <div class="foot">
                    <div>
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
                        <p class="colophon credit">
                            {move || t_string!(i18n, footer.head_credit)}
                            " "
                            <q>
                                <a class="pencil" href=HEAD_SOURCE>
                                    "Base Mesh – 01"
                                </a>
                            </q>
                            " "
                            {move || t_string!(i18n, footer.head_credit_author)}
                            " "
                            <a class="pencil" href=HEAD_LICENCE rel="license">
                                "CC BY 4.0"
                            </a>
                            "."
                        </p>
                    </div>
                    <Explore />
                    <nav aria-labelledby="footer-follow">
                        <h2 id="footer-follow">{move || t_string!(i18n, footer.follow)}</h2>
                        <ul>
                            <li>
                                <a href=LINKEDIN_PROFILE rel="me">
                                    "LinkedIn"
                                </a>
                            </li>
                            <li>
                                <a href=GITHUB_PROFILE rel="me">
                                    "GitHub"
                                </a>
                            </li>
                            <li>
                                <a href=mail_to()>{PUBLIC_EMAIL}</a>
                            </li>
                        </ul>
                    </nav>
                </div>
                <div class="base">
                    <span>{move || t_string!(i18n, footer.copyright, name = &name).to_string()}</span>
                </div>
            </div>
        </footer>
    }
}

/// Every public page, the home page's path included: the bar keeps only
/// the main ones.
#[component]
fn Explore() -> impl IntoView {
    let i18n = use_i18n();
    let section = use_section_link();
    let page = move |page: Page| move || page.path(i18n.get_locale());
    view! {
        <nav aria-labelledby="footer-explore">
            <h2 id="footer-explore">{move || t_string!(i18n, footer.explore)}</h2>
            <ul>
                <li>
                    <a href=page(Page::Projects)>{move || t_string!(i18n, header.work)}</a>
                </li>
                <li>
                    <a href=move || section(HomeSection::Path)>{move || t_string!(i18n, header.path)}</a>
                </li>
                <li>
                    <a href=page(Page::Resume)>{move || t_string!(i18n, header.resume)}</a>
                </li>
                <li>
                    <a href=page(Page::Method)>{move || t_string!(i18n, header.method)}</a>
                </li>
                <li>
                    <a href=page(Page::Reading)>{move || t_string!(i18n, footer.reading)}</a>
                </li>
            </ul>
        </nav>
    }
}
