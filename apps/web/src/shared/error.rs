//! What a server function answers when it does not succeed.
//!
//! Every server function returns `Result<T, AppError>`: the browser gets a
//! typed reason it can match and tell in the reader's language, never a
//! message to search. The server side builds it with the constructors below,
//! which also set the HTTP status and log what the visitor never sees.

use std::fmt;

use leptos::server_fn::ServerFnError;
use leptos::server_fn::codec::JsonEncoding;
use leptos::server_fn::error::{FromServerFnError, ServerFnErrorErr};
use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};
use crate::shared::i18n::Moment;

/// Why a server function did not succeed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum AppError {
    /// The caller lacks the rights it needs (`403`).
    Forbidden,
    /// Nothing is there, or nothing the caller may see (`404`).
    NotFound,
    /// What was sent breaks a rule (`422`).
    Refused(Refusal),
    /// An email could not be sent (`502`).
    Undelivered,
    /// The server failed; the details are in its log (`500`).
    Failed,
    /// The server could not be reached, or its answer was unreadable.
    Unreachable,
}

/// A rule broken by what was sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Refusal {
    /// The address is not an email address.
    InvalidEmail,
    /// The owner cannot be invited as a recruiter.
    OwnerInvited,
    /// Something else still uses it: this thing, by its name.
    InUse(String),
    /// The group still holds skills.
    GroupInUse,
    /// What was written is too short, or too long, to be read.
    Unreadable,
    /// Too many messages from the same place: later.
    TooOften,
    /// Ten comments within the hour: when the next may be written.
    CommentsUntil(Moment),
    /// A comment holds an image, HTML, a heading: more than it may.
    CommentMarkup,
    /// The time to correct a comment has passed.
    TooLate,
    /// The owner keeps this account from commenting.
    Blocked,
    /// This person already belongs to the organisation.
    AlreadyMember,
    /// What it was about changed since the page was read.
    Outdated,
    /// The link is not a web address.
    InvalidLink,
    /// A formula or a figure cannot be drawn: why.
    BrokenFigure(String),
    /// A figure weighs more than a page can carry, in kilobytes.
    HeavyFigure(usize),
    /// The person concerned did not agree to it being published.
    NotAgreed,
    /// The words to keep private are too short, too long or too many.
    PrivateWords,
    /// The address tells something the client keeps private.
    PrivateAddress,
    /// Another page is already at this address.
    AddressTaken,
    /// Another rule, as the domain states it. Only the owner's workshop
    /// shows it.
    Rule(String),
}

impl AppError {
    /// What the page tells the reader, in `locale`.
    pub(crate) fn message(&self, locale: Locale) -> String {
        match self {
            Self::Forbidden => td_string!(locale, errors.forbidden).to_owned(),
            Self::NotFound => td_string!(locale, errors.not_found).to_owned(),
            Self::Refused(Refusal::InvalidEmail) => {
                td_string!(locale, errors.invalid_email).to_owned()
            }
            Self::Refused(Refusal::OwnerInvited) => {
                td_string!(locale, errors.owner_invited).to_owned()
            }
            Self::Refused(Refusal::InUse(by)) => {
                td_string!(locale, errors.in_use, by = by).to_string()
            }
            Self::Refused(Refusal::GroupInUse) => {
                td_string!(locale, errors.group_in_use).to_owned()
            }
            Self::Refused(Refusal::Unreadable) => td_string!(locale, errors.unreadable).to_owned(),
            Self::Refused(Refusal::TooOften) => td_string!(locale, errors.too_often).to_owned(),
            Self::Refused(Refusal::CommentsUntil(again)) => {
                td_string!(locale, errors.comments_until, time = again.local().time()).to_string()
            }
            Self::Refused(Refusal::CommentMarkup) => {
                td_string!(locale, errors.comment_markup).to_owned()
            }
            Self::Refused(Refusal::TooLate) => td_string!(locale, errors.too_late).to_owned(),
            Self::Refused(Refusal::Blocked) => td_string!(locale, errors.blocked).to_owned(),
            Self::Refused(Refusal::AlreadyMember) => {
                td_string!(locale, errors.already_member).to_owned()
            }
            Self::Refused(Refusal::Outdated) => td_string!(locale, errors.outdated).to_owned(),
            Self::Refused(Refusal::InvalidLink) => {
                td_string!(locale, errors.invalid_link).to_owned()
            }
            Self::Refused(Refusal::NotAgreed) => td_string!(locale, errors.not_agreed).to_owned(),
            Self::Refused(Refusal::PrivateWords) => {
                td_string!(locale, errors.private_words).to_owned()
            }
            Self::Refused(Refusal::PrivateAddress) => {
                td_string!(locale, errors.private_address).to_owned()
            }
            Self::Refused(Refusal::AddressTaken) => {
                td_string!(locale, errors.address_taken).to_owned()
            }
            Self::Refused(Refusal::BrokenFigure(why)) => {
                td_string!(locale, errors.broken_figure, why = why).to_string()
            }
            Self::Refused(Refusal::HeavyFigure(weight)) => {
                td_string!(locale, errors.heavy_figure, weight = weight).to_string()
            }
            Self::Refused(Refusal::Rule(rule)) => {
                td_string!(locale, errors.refused, rule = rule).to_string()
            }
            Self::Undelivered => td_string!(locale, errors.undelivered).to_owned(),
            Self::Failed => td_string!(locale, errors.failed).to_owned(),
            Self::Unreachable => td_string!(locale, errors.unreachable).to_owned(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Forbidden => formatter.write_str("forbidden"),
            Self::NotFound => formatter.write_str("not found"),
            Self::Refused(Refusal::InvalidEmail) => formatter.write_str("invalid email"),
            Self::Refused(Refusal::OwnerInvited) => formatter.write_str("the owner is invited"),
            Self::Refused(Refusal::InUse(by)) => write!(formatter, "used by {by}"),
            Self::Refused(Refusal::GroupInUse) => formatter.write_str("the group holds skills"),
            Self::Refused(Refusal::Unreadable) => formatter.write_str("unreadable text"),
            Self::Refused(Refusal::TooOften) => formatter.write_str("too many messages"),
            Self::Refused(Refusal::CommentsUntil(_)) => formatter.write_str("too many comments"),
            Self::Refused(Refusal::CommentMarkup) => formatter.write_str("unsupported markup"),
            Self::Refused(Refusal::TooLate) => formatter.write_str("too late"),
            Self::Refused(Refusal::Blocked) => formatter.write_str("blocked"),
            Self::Refused(Refusal::AlreadyMember) => formatter.write_str("already a member"),
            Self::Refused(Refusal::Outdated) => formatter.write_str("changed since it was read"),
            Self::Refused(Refusal::InvalidLink) => formatter.write_str("invalid link"),
            Self::Refused(Refusal::NotAgreed) => formatter.write_str("not agreed to"),
            Self::Refused(Refusal::PrivateWords) => formatter.write_str("invalid private words"),
            Self::Refused(Refusal::PrivateAddress) => formatter.write_str("address kept private"),
            Self::Refused(Refusal::AddressTaken) => formatter.write_str("address taken"),
            Self::Refused(Refusal::BrokenFigure(why)) => write!(formatter, "broken figure: {why}"),
            Self::Refused(Refusal::HeavyFigure(weight)) => {
                write!(formatter, "figure of {weight} kB")
            }
            Self::Refused(Refusal::Rule(rule)) => write!(formatter, "refused: {rule}"),
            Self::Undelivered => formatter.write_str("undelivered"),
            Self::Failed => formatter.write_str("failed"),
            Self::Unreachable => formatter.write_str("unreachable"),
        }
    }
}

impl std::error::Error for AppError {}

impl FromServerFnError for AppError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(error: ServerFnErrorErr) -> Self {
        match error {
            ServerFnErrorErr::Request(_) | ServerFnErrorErr::Deserialization(_) => {
                Self::Unreachable
            }
            other => {
                #[cfg(feature = "ssr")]
                tracing::error!(error = %other, "server function failed");
                #[cfg(not(feature = "ssr"))]
                let _ = other;
                Self::Failed
            }
        }
    }
}

/// An error of the framework (an extractor): logged, then `500`.
impl From<ServerFnErrorErr> for AppError {
    fn from(error: ServerFnErrorErr) -> Self {
        Self::from_server_fn_error(error)
    }
}

/// An error of the framework: logged, then `500`.
impl From<ServerFnError> for AppError {
    fn from(error: ServerFnError) -> Self {
        #[cfg(feature = "ssr")]
        tracing::error!(%error, "server function failed");
        #[cfg(not(feature = "ssr"))]
        let _ = error;
        Self::Failed
    }
}

#[cfg(feature = "ssr")]
impl AppError {
    /// `403`: the caller lacks the rights it needs.
    pub(crate) fn forbidden() -> Self {
        status(axum::http::StatusCode::FORBIDDEN);
        Self::Forbidden
    }

    /// `404`: nothing the caller may see is there.
    pub(crate) fn not_found() -> Self {
        status(axum::http::StatusCode::NOT_FOUND);
        Self::NotFound
    }

    /// `422`: what was sent breaks `refusal`.
    pub(crate) fn refused(refusal: Refusal) -> Self {
        status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        Self::Refused(refusal)
    }

    /// `422`: what was sent breaks the rule `error` states.
    pub(crate) fn rule(error: &impl fmt::Display) -> Self {
        Self::refused(Refusal::Rule(error.to_string()))
    }

    /// `422`: a formula or a figure readers cannot be given.
    pub(crate) fn figure(problem: sk_document::FigureProblem) -> Self {
        use sk_document::FigureProblem;

        Self::refused(match problem {
            FigureProblem::Broken(why) => Refusal::BrokenFigure(why),
            FigureProblem::TooHeavy { weight } => Refusal::HeavyFigure(weight / 1000),
        })
    }

    /// `502`: an email could not be sent while `doing`.
    pub(crate) fn undelivered(error: &impl fmt::Debug, doing: &str) -> Self {
        tracing::error!(?error, "cannot {doing}: the email was not sent");
        status(axum::http::StatusCode::BAD_GATEWAY);
        Self::Undelivered
    }

    /// `500`: the server failed while `doing`; `error` goes to the log.
    pub(crate) fn failed(error: &impl fmt::Debug, doing: &str) -> Self {
        tracing::error!(?error, "cannot {doing}");
        status(axum::http::StatusCode::INTERNAL_SERVER_ERROR);
        Self::Failed
    }
}

/// Sets the status of the answer being built, for a server function that
/// answers a value yet must not look like a success.
#[cfg(feature = "ssr")]
pub(crate) fn status(code: axum::http::StatusCode) {
    if let Some(response) = leptos::prelude::use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_of_the_network_reads_as_unreachable() {
        let error = AppError::from_server_fn_error(ServerFnErrorErr::Request("offline".into()));

        assert_eq!(error, AppError::Unreachable);
    }

    #[test]
    fn the_error_travels_as_json_and_back() {
        let error = AppError::Refused(Refusal::Rule("a title is needed".into()));

        assert_eq!(AppError::de(error.ser()), error);
    }

    #[test]
    fn every_error_is_told_in_both_languages() {
        for locale in Locale::ALL {
            assert_ne!(AppError::Failed.message(locale), "");
            assert!(
                AppError::Refused(Refusal::Rule("x".into()))
                    .message(locale)
                    .contains('x')
            );
        }
    }
}
