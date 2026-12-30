use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_i18n::I18nContext;

use crate::features::clients::{
    MessageView, ThreadView, fetch_thread, mark_thread_read, send_message,
};
use crate::i18n::{Locale, use_i18n};
use crate::shared::browser;
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Date;

/// How often the thread looks for new messages while it is on screen.
const LOOKS_EVERY: Duration = Duration::from_secs(30);

/// A message, and what is drawn above it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct ThreadLine {
    pub(super) message: MessageView,
    /// The day, above its first message.
    pub(super) day: Option<Date>,
    pub(super) time: String,
    /// Whether what the reader had not read begins here.
    pub(super) is_first_new: bool,
}

/// The thread on screen: it grows with what is sent, and with what others
/// write while it is open.
#[derive(Clone, Copy)]
pub(super) struct ThreadDesk {
    project: StoredValue<String>,
    pub(super) thread: RwSignal<ThreadView>,
    pub(super) draft: RwSignal<String>,
    pub(super) sending: RwSignal<bool>,
    pub(super) refused: RwSignal<Option<String>>,
    /// Older messages are on their way.
    pub(super) reading: RwSignal<bool>,
    hydrated: ReadSignal<bool>,
    i18n: I18nContext<Locale>,
}

impl ThreadDesk {
    pub(super) fn new(project: String, thread: ThreadView) -> Self {
        let desk = Self {
            project: StoredValue::new(project),
            thread: RwSignal::new(thread),
            draft: RwSignal::new(String::new()),
            sending: RwSignal::new(false),
            refused: RwSignal::new(None),
            reading: RwSignal::new(false),
            hydrated: use_hydrated(),
            i18n: use_i18n(),
        };
        // Effects run only in the browser.
        Effect::new(move |_| {
            desk.mark_read();
            let looking = set_interval_with_handle(move || desk.look(), LOOKS_EVERY).ok();
            let back = window_event_listener(leptos::ev::visibilitychange, move |_| desk.look());
            on_cleanup(move || {
                if let Some(looking) = looking {
                    looking.clear();
                }

                back.remove();
            });
        });
        desk
    }

    pub(super) fn lines(self) -> Vec<ThreadLine> {
        let hydrated = self.hydrated.get();
        self.thread.with(|thread| {
            let first_new = thread.first_new().map(|message| message.id.as_str());
            let mut day = None;
            thread
                .messages
                .iter()
                .map(|message| {
                    let clock = message.at.shown(hydrated);
                    let begins = day.replace(clock.day) != Some(clock.day);
                    ThreadLine {
                        message: message.clone(),
                        day: begins.then_some(clock.day),
                        time: clock.time(),
                        is_first_new: first_new == Some(message.id.as_str()),
                    }
                })
                .collect()
        })
    }

    pub(super) fn send(self) {
        let text = self.draft.get_untracked();

        if self.sending.get_untracked() || text.trim().is_empty() {
            return;
        }

        self.sending.set(true);
        self.refused.set(None);
        let project = self.project.get_value();
        let locale = self.i18n.get_locale_untracked();
        spawn_local(async move {
            let sent = send_message(project, text.clone()).await;
            // The page may have been left meanwhile.
            self.sending.try_set(false);

            match sent {
                Ok(message) => {
                    self.thread.try_update(|thread| thread.take(vec![message]));
                    // What was typed since is the next message.
                    self.draft.try_update(|draft| {
                        if *draft == text {
                            draft.clear();
                        }
                    });
                }
                Err(error) => {
                    self.refused.try_set(Some(error.message(locale)));
                }
            }
        });
    }

    pub(super) fn read_older(self) {
        let before = self
            .thread
            .with_untracked(|thread| thread.messages.first().map(|message| message.at));
        self.reading.set(true);
        let project = self.project.get_value();
        let locale = self.i18n.get_locale_untracked();
        spawn_local(async move {
            let page = fetch_thread(project, before).await;
            self.reading.try_set(false);

            match page {
                Ok(page) => {
                    self.thread.try_update(|thread| {
                        thread.more = page.more;
                        thread.take(page.messages);
                    });
                }
                Err(error) => {
                    self.refused.try_set(Some(error.message(locale)));
                }
            }
        });
    }

    /// Takes what was written since, unless nobody is looking. A look that
    /// fails says nothing: the next one is soon.
    fn look(self) {
        if browser::is_hidden() {
            return;
        }

        let Some(project) = self.project.try_get_value() else {
            return;
        };

        spawn_local(async move {
            let Ok(page) = fetch_thread(project, None).await else {
                return;
            };

            let held = self
                .thread
                .try_with_untracked(|thread| thread.messages.last().map(|last| last.at));

            if held.is_some_and(|held| held != page.messages.last().map(|last| last.at)) {
                self.thread.try_update(|thread| thread.take(page.messages));
            }

            self.mark_read();
        });
    }

    /// Tells the server how far the thread was on screen. The line above
    /// what is new stays where it was until the page is opened again.
    fn mark_read(self) {
        if browser::is_hidden() {
            return;
        }

        let unread = self.thread.try_with_untracked(|thread| {
            thread
                .first_new()
                .and_then(|_| thread.messages.last().map(|last| last.at))
        });

        if let (Some(Some(until)), Some(project)) = (unread, self.project.try_get_value()) {
            spawn_local(async move {
                _ = mark_thread_read(project, until).await;
            });
        }
    }
}
