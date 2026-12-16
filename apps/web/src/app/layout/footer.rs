use leptos::prelude::*;

use crate::features::profile::OwnerIdentity;
use crate::shared::components::Logo;
use crate::shared::i18n::{fill, use_messages};

pub(crate) const GITHUB_PROFILE: &str = "https://github.com/socgnachilderic";
const SOURCE_REPOSITORY: &str = "https://github.com/socgnachilderic/sk-website";

/// The foot of every page: who the owner is, where to follow them, and the
/// workshop line that links to the source code.
#[component]
pub(crate) fn SiteFooter(owner: OwnerIdentity) -> impl IntoView {
    let t = use_messages();
    let name = owner.full_name();

    view! {
        <footer class="site-footer">
            <div class="layout-container">
                <div class="foot">
                    <div>
                        <a class="logo" href="#top" aria-label=move || t.get().footer.back_to_top>
                            <Logo />
                        </a>
                        <p>{move || t.get().footer.summary}</p>
                        <p class="colophon">
                            {move || t.get().footer.colophon}
                            " "
                            <a class="pencil" href=SOURCE_REPOSITORY>
                                {move || t.get().footer.source_link}
                            </a>
                            "."
                        </p>
                    </div>
                    <nav aria-labelledby="footer-follow">
                        <h2 id="footer-follow">{move || t.get().footer.follow}</h2>
                        <ul>
                            <li>
                                <a href=GITHUB_PROFILE rel="me">
                                    "GitHub"
                                </a>
                            </li>
                        </ul>
                    </nav>
                </div>
                <div class="base">
                    <span>{move || fill(t.get().footer.copyright, "name", &name)}</span>
                </div>
            </div>
        </footer>
    }
}
