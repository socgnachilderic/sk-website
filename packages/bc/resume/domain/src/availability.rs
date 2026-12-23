use std::str::FromStr;

use chrono::{DateTime, Utc};

/// What the owner may be available for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AvailabilityKind {
    /// A new job, as an employee.
    Position,
    /// A mission or a contract, as a freelancer.
    Mission,
}

/// How available the owner is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvailabilityStatus {
    Available,
    /// Not looking, but every proposal is read.
    Listening,
    Unavailable,
}

/// A code, as stored or sent by a form, that names nothing known.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{code}` is not a known {what}")]
pub struct UnknownCode {
    pub what: &'static str,
    pub code: String,
}

macro_rules! codes {
    ($type:ty, $what:literal, [$($variant:ident => $code:literal),+ $(,)?]) => {
        impl $type {
            pub const ALL: [Self; [$($code),+].len()] = [$(Self::$variant),+];

            /// The code stored and sent by the forms.
            pub fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code),+
                }
            }
        }

        impl FromStr for $type {
            type Err = UnknownCode;

            fn from_str(code: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .into_iter()
                    .find(|value| value.code() == code)
                    .ok_or_else(|| UnknownCode { what: $what, code: code.to_owned() })
            }
        }
    };
}

codes!(AvailabilityKind, "kind of availability", [Position => "position", Mission => "mission"]);
codes!(AvailabilityStatus, "availability status", [
    Available => "available",
    Listening => "listening",
    Unavailable => "unavailable",
]);

/// The owner's availability for one kind of work, dated: a visitor knows
/// whether it is still true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Availability {
    pub kind: AvailabilityKind,
    pub status: AvailabilityStatus,
    pub updated_at: DateTime<Utc>,
}

impl Availability {
    /// The owner states their availability now.
    pub fn state(kind: AvailabilityKind, status: AvailabilityStatus, now: DateTime<Utc>) -> Self {
        Self {
            kind,
            status,
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_read_back() {
        for kind in AvailabilityKind::ALL {
            assert_eq!(kind.code().parse(), Ok(kind));
        }

        for status in AvailabilityStatus::ALL {
            assert_eq!(status.code().parse(), Ok(status));
        }
    }

    #[test]
    fn rejects_unknown_codes() {
        assert!("internship".parse::<AvailabilityKind>().is_err());
        assert!("maybe".parse::<AvailabilityStatus>().is_err());
    }
}
