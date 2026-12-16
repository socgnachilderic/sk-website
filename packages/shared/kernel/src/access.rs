use std::fmt;
use std::str::FromStr;

/// A right held by an account. The identity context hands them out; every
/// context checks them in its use cases, never only in the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grant {
    /// The owner of the website: everything. There is at most one.
    Owner,
}

impl Grant {
    pub const ALL: [Self; 1] = [Self::Owner];

    /// The name stored in the database.
    pub fn code(self) -> &'static str {
        match self {
            Self::Owner => "owner",
        }
    }
}

impl fmt::Display for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A stored name that names no grant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a grant")]
pub struct UnknownGrant(pub String);

impl FromStr for Grant {
    type Err = UnknownGrant;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|grant| grant.code() == code)
            .ok_or_else(|| UnknownGrant(code.to_owned()))
    }
}

/// Who asks for a use case: a visitor, or a signed-in account with its grants,
/// as the identity context established from the session.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Actor {
    #[default]
    Visitor,
    Account {
        id: uuid::Uuid,
        grants: Vec<Grant>,
    },
}

impl Actor {
    pub fn holds(&self, grant: Grant) -> bool {
        matches!(self, Self::Account { grants, .. } if grants.contains(&grant))
    }

    /// The account acting, when it holds `grant`.
    ///
    /// # Errors
    ///
    /// Returns [`AccessDenied`] unless the actor holds `grant`.
    pub fn require(&self, grant: Grant) -> Result<uuid::Uuid, AccessDenied> {
        match self {
            Self::Account { id, grants } if grants.contains(&grant) => Ok(*id),
            _ => Err(AccessDenied { required: grant }),
        }
    }
}

/// A use case refused to an actor without the grant it needs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("access denied: the `{required}` grant is required")]
pub struct AccessDenied {
    pub required: Grant,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_every_grant() {
        for grant in Grant::ALL {
            assert_eq!(grant.code().parse(), Ok(grant));
        }
        assert!("admin".parse::<Grant>().is_err());
    }

    #[test]
    fn only_an_account_holding_the_grant_passes() {
        let owner = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        };
        let member = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![],
        };

        assert!(owner.holds(Grant::Owner));
        assert!(owner.require(Grant::Owner).is_ok());
        assert!(member.require(Grant::Owner).is_err());
        assert!(Actor::Visitor.require(Grant::Owner).is_err());
    }
}
