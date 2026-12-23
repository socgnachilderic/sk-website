//! What the diagram tells: the lifelines, and the arrows of each script.

use super::super::Method;
use crate::i18n::{Locale, td_string};

/// The three lifelines: the person, the site and whoever the method needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lane {
    You,
    Site,
    Third,
}

impl Lane {
    pub(super) fn x(self) -> f64 {
        match self {
            Self::You => 56.0,
            Self::Site => 180.0,
            Self::Third => 304.0,
        }
    }
}

/// One arrow of the diagram. A reply is dashed.
#[derive(Debug, Clone, Copy)]
pub(super) struct Message {
    pub(super) from: Lane,
    pub(super) to: Lane,
    pub(super) label: fn(Locale) -> &'static str,
    pub(super) reply: bool,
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
pub(in crate::app::pages::access) enum Script {
    SignIn(Method),
    SetUp,
}

impl Script {
    /// Whom the site turns to.
    pub(super) fn third(self, locale: Locale) -> &'static str {
        match self {
            Self::SignIn(Method::Password) | Self::SetUp => {
                td_string!(locale, sign_in.trace.identity)
            }
            Self::SignIn(Method::Code) => td_string!(locale, sign_in.trace.inbox),
            Self::SignIn(Method::Passkey) => td_string!(locale, sign_in.trace.device),
        }
    }

    pub(super) fn caption(self, locale: Locale) -> &'static str {
        match self {
            Self::SignIn(Method::Password) => td_string!(locale, sign_in.trace.caption_password),
            Self::SignIn(Method::Code) => td_string!(locale, sign_in.trace.caption_code),
            Self::SignIn(Method::Passkey) => td_string!(locale, sign_in.trace.caption_passkey),
            Self::SetUp => td_string!(locale, sign_in.trace.caption_setup),
        }
    }

    pub(super) fn messages(self) -> &'static [Message] {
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
