use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use leptos_router::hooks::use_location;

use super::{LanguageMenu, ThemeToggle};
use crate::app::routes::Page;
use crate::features::profile::OwnerIdentity;
use crate::shared::browser;
use crate::shared::components::Logo;
use crate::shared::i18n::{Messages, fill, use_lang, use_messages};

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
        let update = move || bar.update(cartouche);
        Effect::new(move |_| update());
        let scroll = window_event_listener(ev::scroll, move |_| update());
        let resize = window_event_listener(ev::resize, move |_| update());
        on_cleanup(move || {
            scroll.remove();
            resize.remove();
        });
        bar
    }

    fn update(self, cartouche: bool) {
        let (scroll_y, most) = browser::scroll();
        self.read.set(if most > 0.0 {
            scroll_y / most * 100.0
        } else {
            0.0
        });
        if cartouche && !browser::media_matches(NARROW) {
            let first_screen = browser::viewport_height() * DOCK_AFTER;
            self.slide_to(if scroll_y < first_screen {
                Dock::Foot
            } else {
                Dock::Top
            });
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
fn use_section_link() -> impl Fn(fn(&Messages) -> &'static str) -> String + Copy {
    let t = use_messages();
    let lang = use_lang();
    let location = use_location();
    move |anchor| {
        let anchor = anchor(t.get());
        let home = Page::Home.path(lang.get());
        if location.pathname.get().trim_end_matches('/') == home {
            format!("#{anchor}")
        } else {
            format!("{home}#{anchor}")
        }
    }
}

/// The bar of the site: the logo and the owner's name, the links to the
/// home page's sections, then the language menu, the theme switch and the
/// way to get in touch. It tightens once the page scrolls, and a ruler along
/// its edge marks how far the reader is.
///
/// With `cartouche`, on wide screens, the bar first rests at the foot of the
/// first screen, like the title block of a drawing.
#[component]
pub(crate) fn SiteHeader(owner: OwnerIdentity, #[prop(optional)] cartouche: bool) -> impl IntoView {
    let t = use_messages();
    let lang = use_lang();
    let section = use_section_link();
    let name = owner.full_name();
    let home_label = {
        let name = name.clone();
        move || fill(t.get().header.home_link, "name", &name)
    };
    let home = move || Page::Home.path(lang.get());
    let bar = BarState::follow_scroll(cartouche);
    let menu_open = RwSignal::new(false);

    view! {
        <a class="skip-link" href="#content">
            {move || t.get().header.skip_link}
        </a>
        {cartouche
            .then(|| {
                view! {
                    <div class="topline" class:gone=move || bar.dock.get() != Dock::Foot>
                        <a class="logo" href=home aria-label=home_label.clone()>
                            <Logo />
                        </a>
                        <span class="cart-sheet">{move || t.get().header.sheet}</span>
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
                    <span>{name}<small>{move || t.get().meta.job_title}</small></span>
                </a>
                <nav aria-label=move || t.get().header.navigation>
                    <ul class="links">
                        <SectionLinks />
                    </ul>
                </nav>
                <div class="tools">
                    <LanguageMenu id="lang-menu" />
                    <ThemeToggle />
                    <a class="btn btn-sm" href=move || section(|t| t.anchors.contact)>
                        {move || t.get().header.contact}
                    </a>
                    <MenuButton open=menu_open />
                </div>
            </div>
        </header>
        <MenuSheet open=menu_open />
    }
}

/// The links to the home page's sections.
#[component]
fn SectionLinks() -> impl IntoView {
    let t = use_messages();
    let section = use_section_link();
    view! {
        <li>
            <a href=move || section(|t| t.anchors.work)>{move || t.get().header.work}</a>
        </li>
        <li>
            <a href=move || section(|t| t.anchors.path)>{move || t.get().header.path}</a>
        </li>
        <li>
            <a href=move || section(|t| t.anchors.method)>{move || t.get().header.method}</a>
        </li>
    }
}

/// Unfolds the menu of narrow screens.
#[component]
fn MenuButton(open: RwSignal<bool>) -> impl IntoView {
    let t = use_messages();
    view! {
        <button
            class="icon-btn menu-btn"
            type="button"
            aria-expanded=move || open.get().to_string()
            aria-controls="menu"
            aria-label=move || {
                let header = &t.get().header;
                if open.get() { header.close_menu } else { header.open_menu }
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
fn MenuSheet(open: RwSignal<bool>) -> impl IntoView {
    let t = use_messages();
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
                    <a href=move || section(|t| t.anchors.contact)>
                        {move || t.get().header.contact}
                    </a>
                </li>
            </ul>
            <LanguageMenu id="lang-menu-sheet" />
        </div>
    }
}
