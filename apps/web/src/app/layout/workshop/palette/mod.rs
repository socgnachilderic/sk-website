//! The command palette. `Ctrl K` (`⌘ K` on a Mac), or the title block's
//! button, opens it over any page of the workshop: typing narrows the
//! commands, the arrows pick one and Enter runs it. Outside a field, `/` puts
//! the cursor in the page's filter.

mod commands;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos_icons::Icon;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_location, use_navigate};

use crate::app::routes::{Page, translate_path};
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::browser;
use commands::{Command, rank};

#[component]
pub(crate) fn Palette(
    /// Whether it is open; the title block's button opens it too.
    open: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let query = RwSignal::new(String::new());
    let chosen = RwSignal::new(0_usize);
    let field = NodeRef::<html::Input>::new();
    let shown = Memo::new(move |_| {
        let locale = i18n.get_locale();
        let items = Command::all()
            .into_iter()
            .map(|command| (command, command.label(locale)))
            .collect::<Vec<_>>();
        query.with(|query| rank(query, &items))
    });
    let run = runner(open);
    shortcuts(open);
    Effect::new(move |_| {
        query.track();
        chosen.set(0);
    });
    Effect::new(move |_| {
        if open.get() {
            query.set(String::new());
            // Once the dialog has left `inert`, on the next turn.
            set_timeout(
                move || {
                    if let Some(field) = field.get_untracked() {
                        _ = field.focus();
                    }
                },
                std::time::Duration::ZERO,
            );
        }
    });
    let on_key = navigation(open, chosen, shown, run);

    view! {
        <div class="palette-scrim" class:open=move || open.get() on:click=move |_| open.set(false)></div>
        <div
            class="palette"
            class:open=move || open.get()
            role="dialog"
            aria-modal="true"
            aria-label=move || t_string!(i18n, admin.palette.title)
            inert=move || !open.get()
        >
            <label class="palette-field">
                <Icon icon=icondata_lu::LuSearch />
                <span class="sr-only">{move || t_string!(i18n, admin.palette.title)}</span>
                <input
                    node_ref=field
                    type="text"
                    role="combobox"
                    autocomplete="off"
                    spellcheck="false"
                    aria-expanded="true"
                    aria-controls="palette-list"
                    aria-activedescendant=move || format!("palette-{}", chosen.get())
                    placeholder=move || t_string!(i18n, admin.palette.placeholder)
                    prop:value=query
                    on:input=move |event| query.set(event_target_value(&event))
                    on:keydown=on_key
                />
                <kbd>"Esc"</kbd>
            </label>
            <ul class="palette-list" id="palette-list" role="listbox">
                {move || {
                    let locale = i18n.get_locale();
                    let shown = shown.get();
                    if shown.is_empty() {
                        return view! { <li class="palette-none">{t_string!(i18n, admin.palette.none)}</li> }
                            .into_any();
                    }
                    shown
                        .into_iter()
                        .enumerate()
                        .map(|(at, command)| view! { <Item command at locale chosen run /> })
                        .collect_view()
                        .into_any()
                }}
            </ul>
            <KeyHints />
        </div>
    }
}

/// The keys the palette answers, at its foot.
#[component]
fn KeyHints() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <p class="palette-keys" aria-hidden="true">
            <span><kbd>"↑"</kbd><kbd>"↓"</kbd>{move || t_string!(i18n, admin.palette.move_keys)}</span>
            <span><kbd>"↵"</kbd>{move || t_string!(i18n, admin.palette.run_key)}</span>
            <span><kbd>"/"</kbd>{move || t_string!(i18n, admin.palette.filter_key)}</span>
        </p>
    }
}

/// The field's keys: the arrows move through the commands shown, Enter runs
/// the chosen one, Escape closes.
fn navigation(
    open: RwSignal<bool>,
    chosen: RwSignal<usize>,
    shown: Memo<Vec<Command>>,
    run: impl Fn(Command) + Copy + 'static,
) -> impl Fn(ev::KeyboardEvent) + 'static {
    move |event| {
        let count = shown.with(Vec::len);
        match event.key().as_str() {
            "ArrowDown" if count > 0 => {
                event.prevent_default();
                chosen.update(|at| *at = (*at + 1) % count);
            }
            "ArrowUp" if count > 0 => {
                event.prevent_default();
                chosen.update(|at| *at = (*at + count - 1) % count);
            }
            "Enter" => {
                event.prevent_default();
                let command = shown.with(|shown| shown.get(chosen.get_untracked()).copied());
                if let Some(command) = command {
                    run(command);
                }
            }
            "Escape" => open.set(false),
            _ => {}
        }
    }
}

#[component]
fn Item(
    command: Command,
    at: usize,
    locale: Locale,
    chosen: RwSignal<usize>,
    run: impl Fn(Command) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <li
            id=format!("palette-{at}")
            role="option"
            aria-selected=move || (chosen.get() == at).to_string()
            on:mousemove=move |_| chosen.set(at)
            on:click=move |_| run(command)
        >
            <Icon icon=command.icon() />
            <span class="palette-label">{command.label(locale)}</span>
            <small>{command.kind(locale)}</small>
        </li>
    }
}

/// What running a command does; the palette closes first.
fn runner(open: RwSignal<bool>) -> impl Fn(Command) + Copy + Send + Sync + 'static {
    let i18n = use_i18n();
    let pathname = use_location().pathname;
    let navigate = StoredValue::new_local(use_navigate());
    let go = move |path: &str| {
        navigate.with_value(|navigate| navigate(path, NavigateOptions::default()));
    };
    move |command| {
        open.set(false);
        let locale = i18n.get_locale_untracked();
        match command {
            Command::Go(section) => {
                if let Some(page) = section.page() {
                    go(page.path(locale));
                }
            }
            Command::Invitations => go(Page::AdminInvitations.path(locale)),
            Command::NewPresentation => {
                go(&format!("{}?new=1", Page::AdminPresentations.path(locale)));
            }
            Command::Invite => go(&format!("{}?invite=1", Page::AdminInvitations.path(locale))),
            Command::ViewSite => go(Page::Home.path(locale)),
            Command::Theme => browser::click(".workshop .theme"),
            Command::Language => {
                let other = if locale == Locale::fr {
                    Locale::en
                } else {
                    Locale::fr
                };
                go(&translate_path(&pathname.get_untracked(), other));
            }
            Command::Fold => browser::click(".workshop .side-fold"),
        }
    }
}

/// `Ctrl K` / `⌘ K` opens or closes the palette from anywhere; `/` goes to
/// the page's filter while the keyboard is not typing in a field. A field
/// that takes a shortcut for itself (the editor's link) has already
/// prevented it: the palette then lets it be.
fn shortcuts(open: RwSignal<bool>) {
    let keys = window_event_listener(ev::keydown, move |event| {
        if event.default_prevented() {
            return;
        }
        let key = event.key();
        if (event.ctrl_key() || event.meta_key()) && key.eq_ignore_ascii_case("k") {
            event.prevent_default();
            open.update(|open| *open = !*open);
        } else if key == "/"
            && !open.get_untracked()
            && !browser::typing()
            && browser::focus("[data-filter]")
        {
            event.prevent_default();
        }
    });
    on_cleanup(move || keys.remove());
}
