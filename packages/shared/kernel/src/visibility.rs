use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Actor, Grant};

/// Who may see a content or a part of it. Every context filters what it
/// returns with it, on the server, so nothing meant for others ever leaves.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// Everyone, search engines included.
    #[default]
    Public,
    /// The owner and the signed-in accounts the owner opened the site to:
    /// recruiters today, clients and organisations later.
    Restricted,
    /// The owner only, such as a draft.
    Private,
}

impl Visibility {
    pub const ALL: [Self; 3] = [Self::Public, Self::Restricted, Self::Private];

    /// The name stored in the database and written in content files.
    pub fn code(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Restricted => "restricted",
            Self::Private => "private",
        }
    }

    pub fn is_public(self) -> bool {
        self == Self::Public
    }

    /// The widest visibility `actor` is admitted to: what they see is the
    /// same as anyone else of that audience, so it can be shared between
    /// them (a cache keys by it, never by the person).
    pub fn widest_for(actor: &Actor) -> Self {
        if actor.holds(Grant::Owner) {
            Self::Private
        } else if actor.holds(Grant::Recruiter) {
            Self::Restricted
        } else {
            Self::Public
        }
    }

    /// Whether `actor` may see what is shown this way.
    pub fn admits(self, actor: &Actor) -> bool {
        match self {
            Self::Public => true,
            Self::Restricted => actor.holds(Grant::Owner) || actor.holds(Grant::Recruiter),
            Self::Private => actor.holds(Grant::Owner),
        }
    }
}

impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A name that names no visibility.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a visibility (public, restricted or private)")]
pub struct UnknownVisibility(pub String);

impl FromStr for Visibility {
    type Err = UnknownVisibility;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|visibility| visibility.code() == code)
            .ok_or_else(|| UnknownVisibility(code.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(grants: &[Grant]) -> Actor {
        Actor::Account {
            id: uuid::Uuid::nil(),
            grants: grants.to_vec(),
        }
    }

    #[test]
    fn each_level_admits_a_narrower_audience() {
        let visitor = Actor::Visitor;
        let client = account(&[Grant::Client]);
        let recruiter = account(&[Grant::Recruiter]);
        let owner = account(&[Grant::Owner]);
        let admitted = |visibility: Visibility| {
            [&visitor, &client, &recruiter, &owner].map(|actor| visibility.admits(actor))
        };

        assert_eq!(admitted(Visibility::Public), [true, true, true, true]);
        assert_eq!(admitted(Visibility::Restricted), [false, false, true, true]);
        assert_eq!(admitted(Visibility::Private), [false, false, false, true]);
        assert_eq!(
            [&visitor, &client, &recruiter, &owner].map(Visibility::widest_for),
            [
                Visibility::Public,
                Visibility::Public,
                Visibility::Restricted,
                Visibility::Private
            ]
        );
    }

    #[test]
    fn reads_back_every_code() {
        for visibility in Visibility::ALL {
            assert_eq!(visibility.code().parse(), Ok(visibility));
        }

        assert!("hidden".parse::<Visibility>().is_err());
    }
}
