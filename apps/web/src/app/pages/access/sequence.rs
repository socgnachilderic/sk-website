//! Signing in, or setting the site up, drawn as a sequence diagram on
//! tracing paper: who talks to whom for the method chosen, inked as the sign-in goes, with the vermilion
//! marble carrying the request on the step in progress. It only illustrates:
//! the form says everything in words.

use leptos::prelude::*;

use super::{Method, Progress};
use crate::i18n::{Locale, td_string, use_i18n};

/// The three lifelines: the person, the site and whoever the method needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lane {
    You,
    Site,
    Third,
}

impl Lane {
    fn x(self) -> f64 {
        match self {
            Self::You => 56.0,
            Self::Site => 180.0,
            Self::Third => 304.0,
        }
    }
}

/// One arrow of the diagram. A reply is dashed.
#[derive(Debug, Clone, Copy)]
struct Message {
    from: Lane,
    to: Lane,
    label: fn(Locale) -> &'static str,
    reply: bool,
}

const fn call(from: Lane, to: Lane, label: fn(Locale) -> &'static str) -> Message {
    Message {
        from,
        to,
        label,
        reply: false,
    }
}

const fn reply(from: Lane, to: Lane, label: fn(Locale) -> &'static str) -> Message {
    Message {
        from,
        to,
        label,
        reply: true,
    }
}

fn session(_: Locale) -> &'static str {
    "200 · session"
}

/// What the diagram tells: a sign-in by one of the methods, or the setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Script {
    SignIn(Method),
    SetUp,
}

impl Script {
    /// Whom the site turns to.
    fn third(self, locale: Locale) -> &'static str {
        match self {
            Self::SignIn(Method::Password) | Self::SetUp => {
                td_string!(locale, sign_in.trace.identity)
            }
            Self::SignIn(Method::Code) => td_string!(locale, sign_in.trace.inbox),
            Self::SignIn(Method::Passkey) => td_string!(locale, sign_in.trace.device),
        }
    }

    fn caption(self, locale: Locale) -> &'static str {
        match self {
            Self::SignIn(Method::Password) => td_string!(locale, sign_in.trace.caption_password),
            Self::SignIn(Method::Code) => td_string!(locale, sign_in.trace.caption_code),
            Self::SignIn(Method::Passkey) => td_string!(locale, sign_in.trace.caption_passkey),
            Self::SetUp => td_string!(locale, sign_in.trace.caption_setup),
        }
    }

    fn messages(self) -> &'static [Message] {
        use Lane::{Site, Third, You};
        const PASSWORD: [Message; 4] = [
            call(You, Site, |l| {
                td_string!(l, sign_in.trace.identifier_password)
            }),
            call(Site, Third, |l| td_string!(l, sign_in.trace.verify)),
            reply(Third, Site, |l| td_string!(l, sign_in.trace.subject)),
            reply(Site, You, session),
        ];
        const CODE: [Message; 5] = [
            call(You, Site, |l| td_string!(l, sign_in.trace.identifier)),
            call(Site, Third, |l| td_string!(l, sign_in.trace.code)),
            reply(Third, You, |l| td_string!(l, sign_in.trace.read)),
            call(You, Site, |l| td_string!(l, sign_in.trace.typed_code)),
            reply(Site, You, session),
        ];
        const PASSKEY: [Message; 6] = [
            call(You, Site, |l| td_string!(l, sign_in.trace.identifier)),
            reply(Site, You, |l| td_string!(l, sign_in.trace.challenge)),
            call(You, Third, |l| td_string!(l, sign_in.trace.sign)),
            reply(Third, You, |l| td_string!(l, sign_in.trace.signature)),
            call(You, Site, |l| td_string!(l, sign_in.trace.signature)),
            reply(Site, You, session),
        ];
        const SET_UP: [Message; 4] = [
            call(You, Site, |l| td_string!(l, sign_in.trace.profile)),
            call(Site, Third, |l| td_string!(l, sign_in.trace.create)),
            reply(Third, Site, |l| td_string!(l, sign_in.trace.created)),
            reply(Site, You, session),
        ];
        match self {
            Self::SignIn(Method::Password) => &PASSWORD,
            Self::SignIn(Method::Code) => &CODE,
            Self::SignIn(Method::Passkey) => &PASSKEY,
            Self::SetUp => &SET_UP,
        }
    }
}

/// How far the drawing has gone: the arrows inked, the one the marble runs
/// along, and the one that was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Trace {
    inked: usize,
    current: Option<usize>,
    refused: Option<usize>,
}

impl Trace {
    fn at(inked: usize, current: Option<usize>) -> Self {
        Self {
            inked,
            current,
            refused: None,
        }
    }

    fn refused(inked: usize) -> Self {
        Self {
            inked,
            current: None,
            refused: Some(inked),
        }
    }

    /// The drawing for a sign-in by `method` at `progress`, the identifier
    /// typed or not, the code sent or not.
    pub(super) fn of(method: Method, progress: Progress, identified: bool, sent: bool) -> Self {
        let waiting = identified.then_some(0);
        let all = Script::SignIn(method).messages().len();
        match (method, progress) {
            (_, Progress::Granted) => Self::at(all, None),
            (Method::Code, Progress::Idle) if sent => Self::at(3, Some(3)),
            (_, Progress::Idle) => Self::at(0, waiting),
            (Method::Code, Progress::Asking) if sent => Self::at(4, Some(4)),
            (Method::Password | Method::Code, Progress::Asking) => Self::at(1, Some(1)),
            (Method::Passkey, Progress::Asking) => Self::at(2, Some(2)),
            (Method::Password, Progress::Refused) => Self::refused(2),
            (Method::Code, Progress::Refused) if !sent => Self::refused(1),
            (Method::Code | Method::Passkey, Progress::Refused) => Self::refused(4),
        }
    }
}

impl Trace {
    /// The drawing for the setup at `progress`.
    pub(super) fn set_up(progress: Progress) -> Self {
        match progress {
            Progress::Idle => Self::at(0, Some(0)),
            Progress::Asking => Self::at(1, Some(1)),
            Progress::Refused => Self::refused(2),
            Progress::Granted => Self::at(4, None),
        }
    }
}

const TOP: f64 = 112.0;
const STEP: f64 = 54.0;

/// The diagram, on the tracing paper beside the form.
#[component]
pub(super) fn Sequence(script: Signal<Script>, trace: Signal<Trace>) -> impl IntoView {
    let i18n = use_i18n();

    let drawing = move || {
        let script = script.get();
        let messages = script.messages();
        #[allow(
            clippy::cast_precision_loss,
            reason = "a handful of arrows, far below the precision of an f64"
        )]
        let height = TOP + messages.len() as f64 * STEP + 24.0;
        let heads = [
            (Lane::You, td_string!(i18n.get_locale(), sign_in.trace.you)),
            (Lane::Site, "skc"),
            (Lane::Third, script.third(i18n.get_locale())),
        ]
        .map(|(lane, name)| {
            let x = lane.x();
            view! {
                <g class="actor">
                    <rect x=x - 46.0 y="24" width="92" height="34" rx="9" />
                    <text x=x y="45.5">{name}</text>
                    <line class="lifeline" x1=x y1="58" x2=x y2=height - 12.0 />
                </g>
            }
        });
        let arrows = messages
            .iter()
            .enumerate()
            .map(|(index, message)| arrow(index, *message, trace))
            .collect_view();
        view! {
            <svg viewBox=format!("0 0 360 {height}") role="presentation">
                {heads}
                {arrows}
            </svg>
        }
    };

    view! {
        <figure class="sequence" aria-hidden="true">
            {drawing}
            <figcaption>{move || script.get().caption(i18n.get_locale())}</figcaption>
        </figure>
    }
}

fn arrow(index: usize, message: Message, trace: Signal<Trace>) -> impl IntoView {
    let i18n = use_i18n();
    #[allow(
        clippy::cast_precision_loss,
        reason = "a handful of arrows, far below the precision of an f64"
    )]
    let y = TOP + index as f64 * STEP;
    let (from, to) = (message.from.x(), message.to.x());
    let direction = (to - from).signum();
    // The arrow stops short of the lifeline it points to.
    let end = to - direction * 4.0;
    let head = format!(
        "M{} {} L{end} {y} L{} {}",
        end - direction * 9.0,
        y - 5.5,
        end - direction * 9.0,
        y + 5.5
    );
    let state = move || {
        let trace = trace.get();
        if trace.refused == Some(index) {
            "message refused"
        } else if trace.current == Some(index) {
            "message current"
        } else if index < trace.inked {
            "message inked"
        } else {
            "message"
        }
    };
    let refused = move || trace.get().refused == Some(index);
    let current = move || trace.get().current == Some(index);

    view! {
        <g class=state class:reply=message.reply>
            <line x1=from y1=y x2=end y2=y pathLength="1" />
            <path class="head" d=head />
            <text x=f64::midpoint(from, to) y=y - 9.0>
                {move || {
                    let locale = i18n.get_locale();
                    if refused() {
                        td_string!(locale, sign_in.trace.refused)
                    } else {
                        (message.label)(locale)
                    }
                }}
            </text>
            <Show when=current>
                <circle
                    class="marble"
                    cx=from
                    cy=y
                    r="5.5"
                    style=format!("--run: {}px", end - from)
                />
            </Show>
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marble_waits_for_an_identifier() {
        let idle = Trace::of(Method::Password, Progress::Idle, false, false);
        let named = Trace::of(Method::Password, Progress::Idle, true, false);

        assert_eq!(idle.current, None);
        assert_eq!(named.current, Some(0));
    }

    #[test]
    fn a_code_sent_inks_the_way_to_the_inbox_and_back() {
        let sent = Trace::of(Method::Code, Progress::Idle, true, true);

        assert_eq!(sent.inked, 3);
        assert_eq!(sent.current, Some(3));
    }

    #[test]
    fn a_sign_in_granted_inks_every_arrow() {
        for method in Method::ALL {
            let trace = Trace::of(method, Progress::Granted, true, true);
            assert_eq!(trace.inked, Script::SignIn(method).messages().len());
            assert_eq!(trace.current, None);
        }
    }

    #[test]
    fn a_refusal_marks_an_arrow_that_exists() {
        for method in Method::ALL {
            for sent in [false, true] {
                let trace = Trace::of(method, Progress::Refused, true, sent);
                let refused = trace.refused.expect("an arrow is refused");
                assert!(refused < Script::SignIn(method).messages().len());
            }
        }
    }
}
