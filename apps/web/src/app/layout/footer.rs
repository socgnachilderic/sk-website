use leptos::prelude::*;

use crate::features::profile::OwnerIdentity;
use crate::shared::components::Logo;
use crate::shared::i18n::{fill, use_messages};

pub(crate) const GITHUB_PROFILE: &str = "https://github.com/socgnachilderic";
const SOURCE_REPOSITORY: &str = "https://github.com/socgnachilderic/sk-website";
/// The work the 3D character's head comes from, and its licence (CC BY 4.0
/// asks for this credit).
const HEAD_SOURCE: &str =
    "https://sketchfab.com/3d-models/base-mesh-01-7fd03337ae85486192094b506722375c";
const HEAD_LICENCE: &str = "https://creativecommons.org/licenses/by/4.0/";

/// The foot of every page: who the owner is, where to follow them, and the
/// workshop line that links to the source code and credits the 3D character's
/// head.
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
                        <p class="colophon credit">
                            {move || t.get().footer.head_credit}
                            " "
                            <q>
                                <a class="pencil" href=HEAD_SOURCE>
                                    "Base Mesh – 01"
                                </a>
                            </q>
                            " "
                            {move || t.get().footer.head_credit_author}
                            " "
                            <a class="pencil" href=HEAD_LICENCE rel="license">
                                "CC BY 4.0"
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
