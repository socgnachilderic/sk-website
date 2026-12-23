//! Measures what the reader of a sent presentation reads: every second the
//! page is in sight, each spot (`[data-spot]`: the hook, the profile, a
//! part) on screen gains a second. The totals go to the server every few
//! seconds, and once more as a beacon when the page is hidden or left. The
//! server keeps them only for an invited recruiter, never for the owner.

use leptos::prelude::*;

/// The snapshot read, for the parts that report a project opened.
#[derive(Debug, Clone)]
pub(super) struct ReadSnapshot(pub(super) String);

/// Starts measuring once the page runs in the browser, and stops, sending
/// what is left, when the page goes.
#[component]
pub(super) fn ReadingTracker(snapshot: String) -> impl IntoView {
    #[cfg(feature = "hydrate")]
    Effect::new(move |started: Option<()>| {
        if started.is_none() {
            browser::track(snapshot.clone());
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = snapshot;
}

/// Reports that the project at `spot` was opened. The page is about to
/// change, so the report leaves as a beacon.
pub(super) fn report_opening(snapshot: Option<&ReadSnapshot>, spot: &str) {
    #[cfg(feature = "hydrate")]
    if let Some(ReadSnapshot(snapshot)) = snapshot {
        browser::beacon(snapshot, "", Some(spot));
    }

    #[cfg(not(feature = "hydrate"))]
    let _ = (snapshot.map(|ReadSnapshot(id)| id), spot);
}

/// `hook:5,section-2:12`, the form the server reads.
#[cfg(any(feature = "hydrate", test))]
fn written(stays: &[(String, u32)]) -> String {
    stays
        .iter()
        .map(|(spot, seconds)| format!("{spot}:{seconds}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Whether a spot spanning `top` to `bottom` (from the top of a window
/// `height` high) is in sight: enough of it, or of the window, shows.
#[cfg(any(feature = "hydrate", test))]
fn in_sight(top: f64, bottom: f64, height: f64) -> bool {
    /// The share of a spot, or of the window it fills, that must show.
    const IN_SIGHT: f64 = 0.35;
    let shown = bottom.min(height) - top.max(0.0);
    let could = (bottom - top).min(height);
    could > 0.0 && shown >= IN_SIGHT * could
}

/// The browser side. It holds no `wasm_bindgen` closure of its own: a
/// closure's signature first met in a page split off the main bundle
/// breaks `wasm-bindgen` once the WASM is split, so the spots are looked
/// at on each second's tick and the page's hiding comes through Leptos.
#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;
    use std::time::Duration;

    use leptos::prelude::*;
    use leptos::server_fn::ServerFn;
    use leptos::task::spawn_local;
    use wasm_bindgen::JsCast;
    use web_sys::VisibilityState;

    use super::{in_sight, written};
    use crate::features::invitations::record_reading;

    /// Seconds between two reports while the page stays open.
    const EVERY: u32 = 15;

    /// What a page being measured holds, released when it goes: the
    /// browser's objects stay on this thread, where the page runs.
    struct Measuring {
        tally: Rc<RefCell<Tally>>,
        on_hide: WindowListenerHandle,
    }

    thread_local! {
        static MEASURING: RefCell<Option<Measuring>> = const { RefCell::new(None) };
    }

    #[derive(Default)]
    struct Tally {
        seconds: BTreeMap<String, u32>,
        ticks: u32,
    }

    impl Tally {
        fn take(&mut self) -> Vec<(String, u32)> {
            std::mem::take(&mut self.seconds).into_iter().collect()
        }
    }

    /// The spots on screen now.
    fn spots_in_sight(document: &web_sys::Document) -> Vec<String> {
        let height = window()
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
            .unwrap_or(0.0);

        let Ok(spots) = document.query_selector_all("[data-spot]") else {
            return Vec::new();
        };

        (0..spots.length())
            .filter_map(|index| spots.item(index)?.dyn_into::<web_sys::Element>().ok())
            .filter(|spot| {
                let frame = spot.get_bounding_client_rect();
                in_sight(frame.top(), frame.bottom(), height)
            })
            .filter_map(|spot| spot.get_attribute("data-spot"))
            .collect()
    }

    pub(super) fn track(snapshot: String) {
        let Some(document) = window().document() else {
            return;
        };

        let tally = Rc::new(RefCell::new(Tally::default()));

        let counted = Rc::clone(&tally);
        let every_second = {
            let snapshot = snapshot.clone();
            let document = document.clone();
            move || {
                if document.visibility_state() != VisibilityState::Visible {
                    return;
                }

                let mut tally = counted.borrow_mut();

                for spot in spots_in_sight(&document) {
                    *tally.seconds.entry(spot).or_default() += 1;
                }

                tally.ticks += 1;

                if tally.ticks % EVERY == 0 {
                    send(&snapshot, &tally.take());
                }
            }
        };
        let interval = set_interval_with_handle(every_second, Duration::from_secs(1)).ok();

        // `visibilitychange` bubbles from the document up to the window.
        let hidden = Rc::clone(&tally);
        let on_hide = {
            let snapshot = snapshot.clone();
            window_event_listener(leptos::ev::visibilitychange, move |_| {
                if document.visibility_state() == VisibilityState::Hidden {
                    beacon(&snapshot, &written(&hidden.borrow_mut().take()), None);
                }
            })
        };

        MEASURING.with_borrow_mut(|measuring| *measuring = Some(Measuring { tally, on_hide }));
        // Leaving the page within the site: what is left goes now.
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }

            let Some(measuring) = MEASURING.with_borrow_mut(Option::take) else {
                return;
            };

            measuring.on_hide.remove();
            send(&snapshot, &measuring.tally.borrow_mut().take());
        });
    }

    /// Sends some totals while the page lives.
    fn send(snapshot: &str, stays: &[(String, u32)]) {
        if stays.is_empty() {
            return;
        }

        let snapshot = snapshot.to_owned();
        let stays = written(stays);
        spawn_local(async move {
            // A lost report costs a few seconds of reading: nothing to tell.
            let _ = record_reading(snapshot, stays, None).await;
        });
    }

    /// Sends a report that must survive the page: the browser delivers it
    /// even as the page closes.
    pub(super) fn beacon(snapshot: &str, stays: &str, opened: Option<&str>) {
        if stays.is_empty() && opened.is_none() {
            return;
        }

        let Ok(form) = web_sys::UrlSearchParams::new() else {
            return;
        };

        form.append("snapshot", snapshot);
        form.append("stays", stays);

        if let Some(opened) = opened {
            form.append("opened", opened);
        }

        let url = <crate::features::invitations::RecordReading as ServerFn>::PATH;
        let _ = window()
            .navigator()
            .send_beacon_with_opt_url_search_params(url, Some(&form));
    }
}

#[cfg(test)]
mod tests {
    use super::{in_sight, written};

    #[test]
    fn a_spot_counts_when_enough_of_it_shows() {
        assert!(in_sight(100.0, 400.0, 800.0), "wholly on screen");
        assert!(in_sight(-150.0, 150.0, 800.0), "half of it");
        assert!(!in_sight(-250.0, 50.0, 800.0), "a sixth of it");
        assert!(!in_sight(900.0, 1_200.0, 800.0), "below the window");
        assert!(
            in_sight(-1_000.0, 2_000.0, 800.0),
            "taller than the window, filling it"
        );
    }

    #[test]
    fn totals_are_written_as_the_server_reads_them() {
        assert_eq!(
            written(&[("hook".to_owned(), 5), ("section-2".to_owned(), 12)]),
            "hook:5,section-2:12"
        );
        assert_eq!(written(&[]), "");
    }
}
