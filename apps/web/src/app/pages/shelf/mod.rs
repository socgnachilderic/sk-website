//! What every workshop list with a shelf shares: the buttons of a row,
//! which move it into the archive, the trash or out of them, and the
//! question asked first when a move takes something off the site or
//! deletes it for good.
//!
//! The archive and the restorations run at once (an archiving can be taken
//! back while its notification shows); the trash asks yes or no, a deletion
//! for good asks for the name typed out.

mod buttons;
mod deleted_on;
mod empty_trash;
mod words;

use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::shared::error::AppError;

pub(crate) use buttons::ShelfButtons;
pub(crate) use deleted_on::DeletedOn;
pub(crate) use empty_trash::EmptyTrashButton;

use crate::features::shelf::ShelfMove;
use crate::i18n::use_i18n;
use crate::shared::components::{Assurance, ConfirmDialog, Toaster};

/// The kinds of work with a shelf, for what is said about them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShelfKind {
    Article,
    Presentation,
}

/// A move asked for on one piece of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShelfAsk {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) motion: ShelfMove,
}

impl ShelfAsk {
    /// What the owner gives before the move runs, if anything.
    fn assurance(&self) -> Option<Assurance> {
        match self.motion {
            ShelfMove::Trash => Some(Assurance::Answer),
            ShelfMove::Delete => Some(Assurance::Typed(self.name.clone())),
            ShelfMove::Archive | ShelfMove::Unarchive | ShelfMove::Restore => None,
        }
    }
}

/// A list's moves: asked by its rows, confirmed in one dialog, run through
/// the server function the page gives. Rows hidden while a move runs come
/// back if it fails.
#[derive(Clone, Copy)]
pub(crate) struct Shelving {
    kind: ShelfKind,
    asking: RwSignal<Option<ShelfAsk>>,
    open: RwSignal<bool>,
    /// Rows moved away, until the list is read again.
    pub(crate) hidden: RwSignal<Vec<String>>,
    request: Callback<ShelfAsk>,
    perform: Callback<ShelfAsk>,
}

impl Shelving {
    /// The moves of a list of `kind`, made by `mover`; `hidden` holds the
    /// rows moved away, and `changed` reads the list again once one is done.
    pub(crate) fn new<F, Fut>(
        kind: ShelfKind,
        mover: F,
        hidden: RwSignal<Vec<String>>,
        changed: Callback<()>,
    ) -> Self
    where
        F: Fn(String, ShelfMove) -> Fut + Copy + Send + Sync + 'static,
        Fut: Future<Output = Result<(), AppError>> + 'static,
    {
        let i18n = use_i18n();
        let toaster = Toaster::use_toaster();
        let asking = RwSignal::new(None::<ShelfAsk>);
        let open = RwSignal::new(false);
        let show_again = move |id: &str| hidden.update(|hidden| hidden.retain(|known| known != id));
        // `announce` is false when the notification was shown beforehand.
        let run = move |ask: ShelfAsk, announce: bool| {
            let locale = i18n.get_locale_untracked();
            spawn_local(async move {
                match mover(ask.id.clone(), ask.motion).await {
                    Ok(()) if announce => {
                        toaster.say(words::done(locale, kind, ask.motion, &ask.name));
                    }
                    Ok(()) => {}
                    Err(_) => {
                        toaster.fail(words::failed(locale));
                        show_again(&ask.id);
                    }
                }

                changed.run(());
            });
        };
        let perform = Callback::new(move |ask: ShelfAsk| {
            hidden.update(|hidden| hidden.push(ask.id.clone()));

            if ask.motion == ShelfMove::Archive {
                // Taken back while its notification shows, it never runs.
                let message = words::done(i18n.get_locale_untracked(), kind, ask.motion, &ask.name);
                let id = ask.id.clone();
                toaster.defer(message, move || run(ask, false), move || show_again(&id));
            } else {
                run(ask, true);
            }
        });
        let request = Callback::new(move |ask: ShelfAsk| {
            if ask.assurance().is_some() {
                asking.set(Some(ask));
                open.set(true);
            } else {
                perform.run(ask);
            }
        });
        Self {
            kind,
            asking,
            open,
            hidden,
            request,
            perform,
        }
    }

    /// Asks for a move: at once, or once confirmed.
    pub(crate) fn ask(self, id: String, name: String, motion: ShelfMove) {
        self.request.run(ShelfAsk { id, name, motion });
    }
}

/// The question a list asks before a move takes work off the site or
/// deletes it: once per list, filled by the row that asked.
#[component]
pub(crate) fn ShelfConfirm(shelving: Shelving) -> impl IntoView {
    let i18n = use_i18n();
    let Shelving {
        kind,
        asking,
        open,
        perform,
        ..
    } = shelving;
    let said = move |of: fn(crate::i18n::Locale, ShelfKind, ShelfMove, &str) -> String| {
        Signal::derive(move || {
            asking.with(|ask| {
                ask.as_ref().map_or_else(String::new, |ask| {
                    of(i18n.get_locale(), kind, ask.motion, &ask.name)
                })
            })
        })
    };
    view! {
        <ConfirmDialog
            open
            id="shelf-confirm"
            title=said(words::question)
            lead=said(words::consequence)
            confirm=said(|locale, _, motion, _| words::button(locale, motion).to_owned())
            assurance=Signal::derive(move || {
                asking.with(|ask| ask.as_ref().and_then(ShelfAsk::assurance).unwrap_or(Assurance::Answer))
            })
            danger=true
            confirmed=Callback::new(move |()| {
                if let Some(ask) = asking.get_untracked() {
                    perform.run(ask);
                }
            })
        />
    }
}
