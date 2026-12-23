use std::time::Duration;

use leptos::prelude::*;
use leptos_icons::Icon;

use super::tone::Tone;

/// How long a notification stays.
const LIFE: Duration = Duration::from_secs(5);
/// How many notifications show at once; the oldest makes way.
const AT_MOST: usize = 3;

/// Something done later: an action waiting for its notification to end, or
/// what takes it back. It owns what it needs, since the part of the page
/// that asked for it may be gone by then.
type Deed = Box<dyn FnOnce() + Send + Sync>;

/// A notification on the shelf.
#[derive(Debug, Clone)]
struct Toast {
    id: u64,
    message: String,
    tone: Tone,
    /// Its action waits, and can be taken back.
    deferred: bool,
}

/// The notifications of a page, at the foot of the window. An action that
/// removes something waits for its notification to end before it runs,
/// so it can still be taken back; leaving the page runs it at once. A
/// failure stays until it is closed; at most three show at once.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Toaster {
    shelf: RwSignal<Vec<Toast>>,
    next: StoredValue<u64>,
    /// Actions waiting for their notification to end, with what takes
    /// each back.
    waiting: StoredValue<Vec<(u64, Deed, Deed)>>,
}

impl Toaster {
    /// Gives the page below a shelf of notifications.
    pub(crate) fn provide() -> Self {
        let toaster = Self {
            shelf: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
            waiting: StoredValue::new(Vec::new()),
        };
        provide_context(toaster);
        on_cleanup(move || {
            let waiting = toaster
                .waiting
                .try_update_value(std::mem::take)
                .unwrap_or_default();

            for (_, act, _) in waiting {
                act();
            }
        });
        toaster
    }

    /// The shelf of the page.
    ///
    /// # Panics
    ///
    /// Outside a page framed by the workshop.
    pub(crate) fn use_toaster() -> Self {
        expect_context()
    }

    /// Tells that something was done.
    pub(crate) fn say(self, message: String) {
        self.push(message, Tone::Success, false);
    }

    /// Tells that something failed: it stays until it is closed.
    pub(crate) fn fail(self, message: String) {
        self.push(message, Tone::Error, false);
    }

    /// Tells that `act` will run, and runs it once the notification ends,
    /// unless the owner takes it back first: then `undone` runs instead.
    pub(crate) fn defer(
        self,
        message: String,
        act: impl FnOnce() + Send + Sync + 'static,
        undone: impl FnOnce() + Send + Sync + 'static,
    ) {
        let id = self.push(message, Tone::Success, true);
        self.waiting
            .update_value(|waiting| waiting.push((id, Box::new(act), Box::new(undone))));
    }

    fn push(self, message: String, tone: Tone, deferred: bool) -> u64 {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        let oldest = self.shelf.with_untracked(|shelf| {
            (shelf.len() >= AT_MOST)
                .then(|| shelf.first().map(|toast| toast.id))
                .flatten()
        });

        if let Some(oldest) = oldest {
            self.end(oldest, false);
        }

        self.shelf.update(|shelf| {
            shelf.push(Toast {
                id,
                message,
                tone,
                deferred,
            });
        });

        if tone != Tone::Error {
            set_timeout(move || self.end(id, false), LIFE);
        }

        id
    }

    /// Takes the notification down: its waiting action runs, unless it was
    /// taken back.
    fn end(self, id: u64, undone: bool) {
        self.shelf
            .try_update(|shelf| shelf.retain(|toast| toast.id != id));
        let deeds = self
            .waiting
            .try_update_value(|waiting| {
                let at = waiting.iter().position(|(waiting, _, _)| *waiting == id)?;
                Some(waiting.remove(at))
            })
            .flatten();

        if let Some((_, act, undo)) = deeds {
            if undone { undo() } else { act() }
        }
    }
}

/// The shelf where the notifications of a page appear.
#[component]
pub(crate) fn ToastShelf(
    /// The name of the button taking an action back.
    #[prop(into)]
    undo_label: Signal<String>,
    /// The name of the button closing a notification.
    #[prop(into)]
    close_label: Signal<String>,
) -> impl IntoView {
    let toaster = Toaster::use_toaster();
    // A failure is read out at once, anything else when the reader is free.
    let shelf = move |urgent: bool| {
        view! {
            <For
                each=move || {
                    toaster
                        .shelf
                        .get()
                        .into_iter()
                        .filter(|toast| (toast.tone == Tone::Error) == urgent)
                        .collect::<Vec<_>>()
                }
                key=|toast| toast.id
                let(toast)
            >
                {
                    let id = toast.id;
                    let deferred = toast.deferred;
                    view! {
                        <div class="toast" class:deferred=deferred data-tone=toast.tone.code()>
                            <span aria-hidden="true">
                                <Icon icon=toast.tone.icon() />
                            </span>
                            <p>{toast.message}</p>
                            {deferred.then(|| view! {
                                <button type="button" on:click=move |_| toaster.end(id, true)>
                                    {undo_label}
                                </button>
                            })}
                            <button class="toast-close" type="button" aria-label=close_label on:click=move |_| toaster.end(id, false)>
                                <Icon icon=icondata_lu::LuX />
                            </button>
                        </div>
                    }
                }
            </For>
        }
    };
    view! {
        <div class="toasts">
            <div role="alert">{shelf(true)}</div>
            <div role="status" aria-live="polite">{shelf(false)}</div>
        </div>
    }
}
