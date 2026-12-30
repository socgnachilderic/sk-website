use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use leptos_router::hooks::use_location;

use super::account_door::{AccountDoor, AccountLink};
use super::early_dock::EARLY_DOCK;
use super::{LanguageMenu, ThemeToggle};
use crate::app::routes::{HomeSection, Page, split_language};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::Logo;

/// Distance scrolled, in pixels, past which the bar tightens.
const TIGHTEN_AFTER: f64 = 8.0;
/// Share of the first screen scrolled past which the cartouche docks at the
/// top.
const DOCK_AFTER: f64 = 0.4;
/// How long the bar takes to slide out of one edge, in milliseconds.
const SLIDE_OUT: u64 = 300;
/// Below this width, the links fold into a menu.
const NARROW: &str = "(max-width: 920px)";

/// Where the bar rests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dock {
    /// At the top of the viewport.
    Top,
    /// At the foot of the first screen, like the title block of a drawing.
    Foot,
}

/// Where the bar is and how it moves, updated as the page scrolls.
#[derive(Debug, Clone, Copy)]
struct BarState {
    dock: RwSignal<Dock>,
    scrolled: RwSignal<bool>,
    leaving: RwSignal<bool>,
    entering: RwSignal<bool>,
    /// Set for one frame, so the bar jumps to the other edge unseen.
    still: RwSignal<bool>,
    /// How far the reader is, in percent of the page.
    read: RwSignal<f64>,
}

impl BarState {
    fn follow_scroll(cartouche: bool) -> Self {
        let bar = Self {
            dock: RwSignal::new(if cartouche { Dock::Foot } else { Dock::Top }),
            scrolled: RwSignal::new(false),
            leaving: RwSignal::new(false),
            entering: RwSignal::new(false),
            still: RwSignal::new(false),
            read: RwSignal::new(0.0),
        };
        let update = move || bar.update(cartouche, true);
        Effect::new(move |_| {
            // Once hydrated, the bar takes its place at once: the early
            // script may already have put it there.
            bar.update(cartouche, false);

            if let Some(nav) = document().query_selector(".nav").ok().flatten() {
                // Were this to fail, the early script would go on agreeing.
                let _ = nav.set_attribute("data-live", "");
            }
        });
        let scroll = window_event_listener(ev::scroll, move |_| update());
        let resize = window_event_listener(ev::resize, move |_| update());
        on_cleanup(move || {
            scroll.remove();
            resize.remove();
        });
        bar
    }

    /// Follows the scroll; `slide` is false to jump to the right edge.
    fn update(self, cartouche: bool, slide: bool) {
        let (scroll_y, most) = browser::scroll();
        self.read.set(if most > 0.0 {
            scroll_y / most * 100.0
        } else {
            0.0
        });

        if cartouche && !browser::media_matches(NARROW) {
            let first_screen = browser::viewport_height() * DOCK_AFTER;

            let next = if scroll_y < first_screen {
                Dock::Foot
            } else {
                Dock::Top
            };

            if slide {
                self.slide_to(next);
            } else {
                self.dock.set(next);
            }

            self.scrolled.set(scroll_y >= first_screen);
        } else {
            self.dock.set(Dock::Top);
            self.scrolled.set(scroll_y > TIGHTEN_AFTER);
        }
    }

    /// The bar never travels across the page: it slides out of one edge,
    /// then into the other.
    fn slide_to(self, next: Dock) {
        if self.dock.get_untracked() == next || self.leaving.get_untracked() {
            return;
        }

        if browser::reduced_motion() {
            self.dock.set(next);
            return;
        }

        self.leaving.set(true);
        set_timeout(
            move || {
                self.still.set(true);
                self.dock.set(next);
                self.leaving.set(false);
                self.entering.set(true);
                request_animation_frame(move || {
                    self.still.set(false);
                    request_animation_frame(move || self.entering.set(false));
                });
            },
            Duration::from_millis(SLIDE_OUT),
        );
    }
}

/// The address of a home page section: on the home page itself, the anchor
/// alone.
pub(super) fn use_section_link() -> impl Fn(HomeSection) -> String + Copy {
    let i18n = use_i18n();
    let location = use_location();
    move |section: HomeSection| {
        let anchor = section.anchor();
        let home = Page::Home.path(i18n.get_locale());

        if location.pathname.get().trim_end_matches('/') == home {
            format!("#{anchor}")
        } else {
            format!("{home}#{anchor}")
        }
    }
}

/// The bar of the site: the logo and the owner's name, the links to the
/// home page's sections, then the language menu, the theme switch, the
/// way to one's account and the way to get in touch. It tightens once the page scrolls, and a ruler along
/// its edge marks how far the reader is.
///
/// With `cartouche`, on wide screens, the bar first rests at the foot of the
/// first screen, like the title block of a drawing.
#[component]
pub(crate) fn SiteHeader(owner: OwnerIdentity, #[prop(optional)] cartouche: bool) -> impl IntoView {
    let i18n = use_i18n();
    let section = use_section_link();
    let name = owner.full_name();
    let title = move || owner.title(i18n.get_locale()).to_owned();
    let home_label = {
        let name = name.clone();
        move || t_string!(i18n, header.home_link, name = &name).to_string()
    };
    let home = move || Page::Home.path(i18n.get_locale());
    let bar = BarState::follow_scroll(cartouche);
    let menu_open = RwSignal::new(false);
    let door = AccountDoor::new();

    view! {
        <a class="skip-link" href="#content">
            {move || t_string!(i18n, header.skip_link)}
        </a>
        {cartouche
            .then(|| {
                view! {
                    <div class="topline" class:gone=move || bar.dock.get() != Dock::Foot>
                        <a class="logo" href=home aria-label=home_label.clone()>
                            <Logo />
                        </a>
                        <span class="cart-sheet">{move || t_string!(i18n, header.sheet)}</span>
                    </div>
                }
            })}
        <header
            class="nav"
            id="top"
            class:cartouche=cartouche
            class:sheet-foot=move || bar.dock.get() == Dock::Foot
            class:scrolled=bar.scrolled
            class:leaving=bar.leaving
            class:entering=bar.entering
            class:no-anim=bar.still
        >
            <span class="nav-ruler" aria-hidden="true">
                <i style:left=move || format!("{:.2}%", bar.read.get())></i>
            </span>
            <div class="layout-container nav-row">
                <a class="logo" href=home aria-label=home_label>
                    <Logo />
                    <span>{name}<small>{title}</small></span>
                </a>
                <nav aria-label=move || t_string!(i18n, header.navigation)>
                    <ul class="links">
                        <SectionLinks />
                    </ul>
                </nav>
                <div class="tools">
                    <LanguageMenu id="lang-menu" />
                    <ThemeToggle />
                    <AccountLink door class="nav-account" />
                    <a class="btn btn-sm" href=move || section(HomeSection::Contact)>
                        {move || t_string!(i18n, header.contact)}
                    </a>
                    <MenuButton open=menu_open />
                </div>
            </div>
        </header>
        {cartouche.then(|| view! { <script inner_html=EARLY_DOCK></script> })}
        <MenuSheet open=menu_open door />
    }
}

/// The home page, the projects, the résumé and the method. The home page's
/// sections are reached from the page itself and from the footer.
#[component]
fn SectionLinks() -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    // Where the reader is, within the language.
    let segments = Memo::new(move |_| {
        split_language(&location.pathname.read())
            .map(|(_, segments)| segments.to_owned())
            .unwrap_or_default()
    });
    // A section holds its pages too: the projects the case studies, the
    // articles each article.
    let link = move |page: Page, holds_more: bool| {
        let current = move || {
            segments.with(|here| {
                here == page.segments()
                    || (holds_more && here.starts_with(&format!("{}/", page.segments())))
            })
        };
        (
            move || page.path(i18n.get_locale()),
            move || current().then_some("page"),
        )
    };
    let (home, in_home) = link(Page::Home, false);
    let (resume, in_resume) = link(Page::Resume, false);
    let (method, in_method) = link(Page::Method, false);
    let (projects, in_projects) = link(Page::Projects, true);
    let (articles, in_articles) = link(Page::Articles, true);
    view! {
        <li>
            <a href=home aria-current=in_home>
                {move || t_string!(i18n, header.home)}
            </a>
        </li>
        <li>
            <a href=projects aria-current=in_projects>
                {move || t_string!(i18n, header.work)}
            </a>
        </li>
        <li>
            <a href=resume aria-current=in_resume>
                {move || t_string!(i18n, header.resume)}
            </a>
        </li>
        <li>
            <a href=articles aria-current=in_articles>
                {move || t_string!(i18n, header.articles)}
            </a>
        </li>
        <li>
            <a href=method aria-current=in_method>
                {move || t_string!(i18n, header.method)}
            </a>
        </li>
    }
}

/// Unfolds the menu of narrow screens.
#[component]
fn MenuButton(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <button
            class="icon-btn menu-btn"
            type="button"
            aria-expanded=move || open.get().to_string()
            aria-controls="menu"
            aria-label=move || {
                if open.get() {
                    t_string!(i18n, header.close_menu)
                } else {
                    t_string!(i18n, header.open_menu)
                }
            }
            on:click=move |_| open.update(|open| *open = !*open)
        >
            <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M4 7h16M4 12h16M4 17h10" />
            </svg>
        </button>
    }
}

/// The menu of narrow screens, unfolded under the bar. Following one of its
/// links folds it.
#[component]
fn MenuSheet(open: RwSignal<bool>, door: AccountDoor) -> impl IntoView {
    let i18n = use_i18n();
    let section = use_section_link();
    view! {
        <div
            class="sheet"
            id="menu"
            data-open=move || open.get().to_string()
            on:click=move |event| {
                let on_link = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .is_some_and(|target| target.closest("a").ok().flatten().is_some());

                if on_link {
                    open.set(false);
                }
            }
        >
            <ul>
                <SectionLinks />
                <li>
                    <a href=move || section(HomeSection::Contact)>
                        {move || t_string!(i18n, header.contact)}
                    </a>
                </li>
                <li>
                    <AccountLink door />
                </li>
            </ul>
            <LanguageMenu id="lang-menu-sheet" />
        </div>
    }
}
