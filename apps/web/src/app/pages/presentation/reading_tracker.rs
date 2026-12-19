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

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::rc::Rc;
    use std::time::Duration;

    use leptos::prelude::*;
    use leptos::server_fn::ServerFn;
    use leptos::task::spawn_local;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{
        IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, VisibilityState,
    };

    use super::written;
    use crate::features::invitations::record_reading;

    /// Seconds between two reports while the page stays open.
    const EVERY: u32 = 15;
    /// The share of a spot that must be on screen for it to count.
    const IN_SIGHT: f64 = 0.35;

    /// What a page being measured holds, released when it goes. The
    /// browser objects stay on this thread, where the page runs.
    struct Measuring {
        observer: IntersectionObserver,
        _on_sight: Closure<dyn FnMut(js_sys::Array)>,
        on_hide: Closure<dyn FnMut()>,
        document: web_sys::Document,
        tally: Rc<RefCell<Tally>>,
    }

    thread_local! {
        static MEASURING: RefCell<Option<Measuring>> = const { RefCell::new(None) };
    }

    #[derive(Default)]
    struct Tally {
        in_sight: BTreeSet<String>,
        seconds: BTreeMap<String, u32>,
        ticks: u32,
    }

    impl Tally {
        fn take(&mut self) -> Vec<(String, u32)> {
            std::mem::take(&mut self.seconds).into_iter().collect()
        }
    }

    pub(super) fn track(snapshot: String) {
        let Some(document) = window().document() else {
            return;
        };
        let tally = Rc::new(RefCell::new(Tally::default()));

        let seen = Rc::clone(&tally);
        let on_sight = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let mut tally = seen.borrow_mut();
            for entry in entries.iter() {
                let entry: IntersectionObserverEntry = entry.unchecked_into();
                let Some(spot) = entry.target().get_attribute("data-spot") else {
                    continue;
                };
                if entry.is_intersecting() {
                    tally.in_sight.insert(spot);
                } else {
                    tally.in_sight.remove(&spot);
                }
            }
        });
        let options = IntersectionObserverInit::new();
        options.set_threshold(&wasm_bindgen::JsValue::from_f64(IN_SIGHT));
        let Ok(observer) =
            IntersectionObserver::new_with_options(on_sight.as_ref().unchecked_ref(), &options)
        else {
            return;
        };
        if let Ok(spots) = document.query_selector_all("[data-spot]") {
            for index in 0..spots.length() {
                if let Some(spot) = spots.item(index).and_then(|node| node.dyn_into().ok()) {
                    observer.observe(&spot);
                }
            }
        }

        let counted = Rc::clone(&tally);
        let every_second = {
            let snapshot = snapshot.clone();
            let document = document.clone();
            move || {
                if document.visibility_state() != VisibilityState::Visible {
                    return;
                }
                let mut tally = counted.borrow_mut();
                for spot in tally.in_sight.clone() {
                    *tally.seconds.entry(spot).or_default() += 1;
                }
                tally.ticks += 1;
                if tally.ticks % EVERY == 0 {
                    send(&snapshot, &tally.take());
                }
            }
        };
        let interval = set_interval_with_handle(every_second, Duration::from_secs(1)).ok();

        let hidden = Rc::clone(&tally);
        let on_hide = {
            let snapshot = snapshot.clone();
            let document = document.clone();
            Closure::<dyn FnMut()>::new(move || {
                if document.visibility_state() == VisibilityState::Hidden {
                    beacon(&snapshot, &written(&hidden.borrow_mut().take()), None);
                }
            })
        };
        let _ = document
            .add_event_listener_with_callback("visibilitychange", on_hide.as_ref().unchecked_ref());

        MEASURING.with_borrow_mut(|measuring| {
            *measuring = Some(Measuring {
                observer,
                _on_sight: on_sight,
                on_hide,
                document,
                tally,
            });
        });
        // Leaving the page within the site: what is left goes now.
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }
            let Some(measuring) = MEASURING.with_borrow_mut(Option::take) else {
                return;
            };
            measuring.observer.disconnect();
            let _ = measuring.document.remove_event_listener_with_callback(
                "visibilitychange",
                measuring.on_hide.as_ref().unchecked_ref(),
            );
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
    use super::written;

    #[test]
    fn totals_are_written_as_the_server_reads_them() {
        assert_eq!(
            written(&[("hook".to_owned(), 5), ("section-2".to_owned(), 12)]),
            "hook:5,section-2:12"
        );
        assert_eq!(written(&[]), "");
    }
}
