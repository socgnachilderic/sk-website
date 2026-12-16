//! The three ways to prove who one is.

use icondata_lu::{LuFingerprint, LuKeyRound, LuMail};

use crate::i18n::{Locale, td_string};

/// How the person proves who they are, once they have named their account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::app::pages::access) enum Method {
    Password,
    Code,
    Passkey,
}

impl Method {
    pub(in crate::app::pages::access) const ALL: [Self; 3] =
        [Self::Password, Self::Code, Self::Passkey];

    pub(in crate::app::pages::access) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Password => td_string!(locale, sign_in.methods.password),
            Self::Code => td_string!(locale, sign_in.methods.code),
            Self::Passkey => td_string!(locale, sign_in.methods.passkey),
        }
    }

    pub(in crate::app::pages::access) fn code(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Code => "code",
            Self::Passkey => "passkey",
        }
    }

    pub(in crate::app::pages::access) fn icon(self) -> icondata_core::Icon {
        match self {
            Self::Password => LuKeyRound,
            Self::Code => LuMail,
            Self::Passkey => LuFingerprint,
        }
    }
}
