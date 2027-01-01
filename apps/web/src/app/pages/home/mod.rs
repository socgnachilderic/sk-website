//! The home page: the journey of a request across a system, told as the
//! visitor scrolls. A marble runs a circuit drawn on a sheet of tracing paper
//! while the chapters, one per layer, scroll over it.

mod chapters;
mod character;
mod circuit;
mod contact;
mod early_step;
mod featured_articles;
mod posts;
mod project_rail;
mod project_tile;
mod testimonials;
mod track;
mod typewriter;

use leptos::html::{Div, Section};
use leptos::prelude::*;

use self::chapters::Chapters;
use self::character::Character;
#[cfg(feature = "ssr")]
pub(crate) use self::character::start_script;
use self::circuit::Circuit;
use self::contact::ContactCard;
pub(crate) use self::early_step::EARLY_STEP;
use self::featured_articles::FeaturedArticles;
use self::posts::NotablePosts;
use self::testimonials::Testimonials;
use self::track::{CHAPTERS, Stops, Track};
use crate::app::layout::{
    PageMeta, SOURCE_REPOSITORY, SiteFooter, SiteHeader, WithOwner, use_readout,
};
use crate::app::routes::{HomeSection, Page};
use crate::features::availability::{provide_availabilities, share_line};
use crate::features::profile::OwnerIdentity;
use crate::features::quotes::{QuoteView, fetch_journey_quotes};
use crate::features::site_pages::{SiteCopy, Spot};
use crate::i18n::{scope_locale, t_string, td_string, use_i18n};
use crate::shared::browser::{self, Point, bounds};
use crate::shared::error::AppError;

/// The quotes of the journey, in the page's language.
type JourneyQuotes = Resource<Result<Vec<QuoteView>, AppError>>;

/// Spacing of the samples taken along the rail, in drawing units.
const SAMPLE_SPACING: f64 = 2.0;
/// The drawing's size, in drawing units.
const DRAWING: Point = (600.0, 780.0);
/// Below this width, the drawing sits above the chapters instead of beside.
const NARROW: &str = "(max-width: 920px)";
/// Share of the viewport the drawing takes on narrow screens.
const NARROW_STAGE: f64 = 0.46;
/// How long the prologue lasts once the page is shown, in milliseconds.
const PROLOGUE: u32 = 3300;

/// The state of the journey that the drawing and the chapters share.
#[derive(Debug, Clone, Copy)]
pub(super) struct Journey {
    /// Reading progress: `0` on the greeting, `7` on the response.
    progress: RwSignal<f64>,
    /// How far along the rail the marble is, and the rail's length (`0`
    /// until it is measured in the browser).
    length: RwSignal<f64>,
    total: RwSignal<f64>,
    marble: RwSignal<Point>,
    /// How many years of the way back the marble has passed.
    ticks: RwSignal<usize>,
    /// The heading's phrases, and how much is written: `(phrase, characters)`.
    phrases: Signal<Vec<String>>,
    typed: RwSignal<(usize, usize)>,
    /// Where the pointer is, in client pixels: the character looks at it.
    pointer: RwSignal<Option<Point>>,
}

impl Journey {
    fn new(first_name: String) -> Self {
        let i18n = use_i18n();
        let copy = SiteCopy::use_copy();
        let phrases = Signal::derive(move || {
            let locale = i18n.get_locale();
            vec![
                td_string!(locale, home.phrases.greeting, first_name = &first_name).to_string(),
                copy.text(Spot::PhraseDesign, locale),
                copy.text(Spot::PhraseCode, locale),
                copy.text(Spot::PhraseRun, locale),
            ]
        });
        let written = phrases.with_untracked(|phrases| phrases[0].chars().count());
        Self {
            progress: RwSignal::new(0.0),
            length: RwSignal::new(0.0),
            total: RwSignal::new(0.0),
            marble: RwSignal::new(track::ANCHORS[0]),
            ticks: RwSignal::new(0),
            phrases,
            typed: RwSignal::new((0, written)),
            pointer: RwSignal::new(None),
        }
    }

    /// The chapter being read.
    fn step(self) -> Memo<usize> {
        Memo::new(move |_| track::step(self.progress.get()))
    }
}

#[component]
pub(crate) fn HomePage() -> impl IntoView {
    let i18n = use_i18n();
    let quotes: JourneyQuotes = Resource::new(move || i18n.get_locale(), fetch_journey_quotes);
    let availabilities = provide_availabilities();

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let title = Signal::derive(move || t_string!(i18n, meta.home_title, name = &name).to_string());
            // The link preview opens with the availability, once stated.
            let share = Signal::derive(move || {
                let stated = availabilities.get().and_then(Result::ok).unwrap_or_default();
                let line = share_line(i18n.get_locale(), &stated);
                let rest = t_string!(i18n, meta.share_description);
                line.map_or_else(|| rest.to_owned(), |line| format!("{line} {rest}"))
            });
            view! {
                <PageMeta title page=Some(Page::Home) share />
                <SiteHeader owner=owner.clone() cartouche=true />
                <main id="content" tabindex="-1">
                    <JourneyView first_name=owner.first_name.clone() quotes />
                    <FeaturedArticles />
                    <Testimonials />
                    <NotablePosts />
                    <ContactCard first_name=owner.first_name.clone() />
                </main>
                <SiteFooter owner=owner.clone() />
                <Greeting owner />
            }
        } />
    }
}

#[component]
fn JourneyView(first_name: String, quotes: JourneyQuotes) -> impl IntoView {
    let i18n = use_i18n();
    let journey = Journey::new(first_name);
    let step = journey.step();
    let schema = Memo::new(move |_| track::shows_schema(journey.progress.get()));
    let stage = NodeRef::<Div>::new();
    let art = NodeRef::<Div>::new();
    let chapters: [NodeRef<Section>; CHAPTERS] = std::array::from_fn(|_| NodeRef::new());

    follow_scroll(journey, stage, chapters);
    follow_pointer(journey, art, schema);
    end_prologue();

    view! {
        <div class="journey">
            <div
                class="stage"
                class:schema=schema
                data-step=move || step.get().to_string()
                node_ref=stage
            >
                <div class="art" aria-hidden="true" node_ref=art>
                    <Circuit journey />
                    <Character step schema pointer=journey.pointer />
                </div>
                <button
                    class="skip"
                    type="button"
                    on:click=move |_| browser::set_root_class("prologue", false)
                >
                    {move || t_string!(i18n, home.skip_intro)}
                </button>
            </div>
            <Chapters journey quotes refs=chapters />
            <script inner_html=EARLY_STEP></script>
        </div>
    }
}

/// Moves the marble as the visitor scrolls: the rail is measured once, then
/// each frame reads where the chapters are.
fn follow_scroll(journey: Journey, stage: NodeRef<Div>, chapters: [NodeRef<Section>; CHAPTERS]) {
    let geometry = StoredValue::new(None::<(Track, Stops)>);
    let frame_pending = StoredValue::new(false);

    let render = move || {
        frame_pending.set_value(false);
        geometry.with_value(|geometry| {
            let Some((track, stops)) = geometry else {
                return;
            };

            let rects: Vec<(f64, f64)> = chapters
                .iter()
                .filter_map(|chapter| chapter.get_untracked())
                .map(|chapter| {
                    let (_, top, _, height) = bounds(&chapter);
                    (top, height)
                })
                .collect();
            let viewport = browser::viewport_height();

            // On narrow screens the drawing sits on top: the eye reads below it.
            let top = if browser::media_matches(NARROW) {
                let nav = document()
                    .query_selector(".nav")
                    .ok()
                    .flatten()
                    .map_or(0.0, |nav| bounds(&nav).3);
                nav + viewport * NARROW_STAGE
            } else {
                0.0
            };

            let mut progress = track::progress(&rects, top + (viewport - top) / 2.0);

            if browser::reduced_motion() {
                // Step by step, without continuous motion.
                progress = progress.round();
            }

            let length = stops.length_at(progress);
            journey.progress.set(progress);
            journey.length.set(length);
            journey.marble.set(track.point_at(length));
            journey.ticks.set(stops.ticks_passed(length));
        });
    };
    let schedule = move || {
        if !frame_pending.get_value() {
            frame_pending.set_value(true);
            request_animation_frame(render);
        }
    };

    Effect::new(move |_| {
        let Some(stage) = stage.get() else { return };

        let Ok(Some(rail)) = stage.query_selector(".rail-line") else {
            return;
        };

        let (total, points) = browser::sample_path(&rail, SAMPLE_SPACING);

        if let Some(track) = Track::new(SAMPLE_SPACING, total, points) {
            let stops = Stops::measure(&track);
            journey.total.set(track.total());
            geometry.set_value(Some((track, stops)));
            render();
        }

        // The page follows the scroll from now on: the early script stops.
        // Were this to fail, it would go on setting the same step.
        let _ = stage.set_attribute("data-live", "");
    });

    let scroll = window_event_listener(leptos::ev::scroll, move |_| schedule());
    let resize = window_event_listener(leptos::ev::resize, move |_| schedule());
    on_cleanup(move || {
        scroll.remove();
        resize.remove();
    });
}

/// The character looks at the pointer, and over the drawing a readout gives
/// the drawing coordinates under the crosshair.
fn follow_pointer(journey: Journey, art: NodeRef<Div>, schema: Memo<bool>) {
    let readout = use_readout();
    let moved = window_event_listener(leptos::ev::pointermove, move |event| {
        let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
        journey.pointer.set(Some((x, y)));

        let Some(art) = art.get_untracked() else {
            return;
        };

        let Ok(Some(svg)) = art.query_selector("svg") else {
            return;
        };

        let (left, top, width, height) = bounds(&svg);

        if width <= 0.0 {
            return;
        }

        let (art_left, art_top, art_width, art_height) = bounds(&art);
        let over_art = (art_left..=art_left + art_width).contains(&x)
            && (art_top..=art_top + art_height).contains(&y);

        if over_art && browser::fine_pointer() && !readout.measuring() {
            let drawing = (
                (x - left) / width * DRAWING.0,
                (y - top) / height * DRAWING.1,
            );
            readout.show(
                format!("x {:>3.0}  y {:>3.0}", drawing.0, drawing.1),
                (x, y),
                schema.get_untracked(),
            );
        } else if !readout.measuring() {
            readout.hide();
        }
    });
    on_cleanup(move || moved.remove());
}

/// The prologue, played by the stylesheet on the first visit of a session
/// (see the document's head script), ends by itself; the class is then
/// removed so that coming back to the page does not play it again.
fn end_prologue() {
    Effect::new(move |_| {
        if browser::has_root_class("prologue") {
            leptos::task::spawn_local(async {
                browser::sleep(PROLOGUE).await;
                browser::set_root_class("prologue", false);
            });
        }
    });
}

/// A word for those who open the developer tools, and a tab title that
/// answers like a server: « 200 OK » once the page is ready, a pending
/// request while the tab is hidden.
#[component]
fn Greeting(owner: OwnerIdentity) -> impl IntoView {
    const LOGO: &str = "\n  ▄▄▄  ▄  ▄  ▄▄▄\n  ▀▄▄  █▄▀  █\n  ▄▄▀  █ ▀▄ ▀▄▄\n";
    let i18n = use_i18n();
    let name = owner.full_name();

    // Shows `flash` for a moment, unless the title changed meanwhile.
    let flash = move |flash: String, milliseconds: u32| {
        let title = browser::document_title();
        browser::set_document_title(&flash);
        leptos::task::spawn_local(async move {
            browser::sleep(milliseconds).await;

            if browser::document_title() == flash {
                browser::set_document_title(&title);
            }
        });
    };

    Effect::new(move |_| {
        let locale = scope_locale!(i18n.get_locale_untracked(), greeting);
        let contact = format!(
            "{}#{}",
            browser::page_address(),
            HomeSection::Contact.anchor()
        );
        let body = td_string!(
            locale,
            console_body,
            source = SOURCE_REPOSITORY,
            contact = contact
        )
        .to_string();
        browser::log_greeting(LOGO, td_string!(locale, console_title), &body);
        flash(
            td_string!(locale, tab_ready, name = &name).to_string(),
            1800,
        );
    });

    let hidden_title = StoredValue::new(String::new());
    let visibility = leptos_use::use_document_visibility();
    // On each change only, not on the first run.
    Effect::new(move |previous: Option<leptos::web_sys::VisibilityState>| {
        let state = visibility.get();

        if previous.is_none_or(|previous| previous == state) {
            return state;
        }

        let locale = scope_locale!(i18n.get_locale_untracked(), greeting);

        if state == leptos::web_sys::VisibilityState::Hidden {
            hidden_title.set_value(browser::document_title());
            browser::set_document_title(td_string!(locale, tab_waiting));
        } else {
            let title = hidden_title.get_value();

            if !title.is_empty() {
                browser::set_document_title(&title);
            }

            flash(td_string!(locale, tab_back).to_owned(), 1400);
        }

        state
    });
}
